use std::cell::Cell;
use std::collections::HashMap;
use std::mem;
use std::rc::Rc;

use crate::ast::{self, Block, Expression, InfixOperator, PrefixOperator, Program, Statement};
use crate::environment::{self, Env};
use crate::object::{Builtin, Function, HashKey, Object};

mod builtins;
mod error;
pub use error::EvalError;

thread_local! {
    /// How many Monkey calls are running on this thread. Thread-local, so
    /// tests running in parallel threads don't see each other's calls.
    static DEPTH: Cell<usize> = const { Cell::new(0) };
}

/// The most Monkey calls that may run at once. Each call recurses through
/// several Rust functions, so too many overflow the stack and abort the
/// process; past this limit, a call is an [`EvalError::CallDepthExceeded`]
/// instead. Chosen for debug builds, whose frames are largest: the REPL's
/// stack (see `main.rs`) holds about 6,000 calls there.
const MAX_DEPTH: usize = 1000;

/// Counts one running call in [`DEPTH`] while it lives. Dropping it counts
/// the call out again, on every way out of [`apply_function`] (`?`
/// included), so an error never leaves the count too high. Bind it to a
/// named variable (`let _depth = …`): `let _ = …` drops it at once, which the
/// `let_underscore_drop` lint in `Cargo.toml` reports.
#[must_use = "dropping the guard counts the call out immediately; bind it with `let _depth = …`"]
struct DepthGuard;

impl DepthGuard {
    fn enter() -> Result<Self, EvalError> {
        let depth = DEPTH.get();
        if depth >= MAX_DEPTH {
            Err(EvalError::CallDepthExceeded)
        } else {
            DEPTH.set(depth + 1);
            Ok(Self)
        }
    }
}

impl Drop for DepthGuard {
    fn drop(&mut self) {
        DEPTH.set(DEPTH.get() - 1);
    }
}

#[derive(Debug)]
enum Unwind {
    Return(Object),
    Error(EvalError),
}

impl From<EvalError> for Unwind {
    fn from(error: EvalError) -> Self {
        Unwind::Error(error)
    }
}

type Result<T, E = Unwind> = std::result::Result<T, E>;

/// Evaluates `program` in `env` and returns the value of its last statement.
///
/// Bindings made by `let` stay in `env`, so the REPL can pass the same
/// environment for every line. A top-level `return` ends the program early
/// with its value. An empty program, or one ending in `let`, gives `None`;
/// `Some(Object::Null)` is a real `null` value, e.g. from `if (false) { 1 }`.
///
/// # Errors
///
/// Returns an [`EvalError`] if evaluation fails, e.g. on a type mismatch, an
/// unknown operator, an undefined identifier, or a call of something that is
/// not a function. Evaluation stops at the first error.
pub fn eval(program: &Program, env: &Env) -> Result<Option<Object>, EvalError> {
    match eval_block(program, env) {
        Ok(object) => Ok(object),
        Err(Unwind::Return(object)) => Ok(Some(object)),
        Err(Unwind::Error(error)) => Err(error),
    }
}

fn eval_block(block: &Block, env: &Env) -> Result<Option<Object>> {
    let mut result = None;
    for statement in &block.statements {
        result = eval_statement(statement, env)?;
    }
    Ok(result)
}

fn eval_statement(statement: &Statement, env: &Env) -> Result<Option<Object>> {
    match statement {
        Statement::Let { name, value } => {
            let value = eval_expression(value, env)?;
            env.borrow_mut().set(name, value);
            Ok(None)
        }
        Statement::Return(value) => {
            let value = eval_expression(value, env)?;
            Err(Unwind::Return(value))
        }
        Statement::Expression(expression) => eval_expression(expression, env).map(Some),
    }
}

fn eval_expression(expression: &Expression, env: &Env) -> Result<Object> {
    match expression {
        Expression::Integer(number) => Ok(Object::Integer(*number)),
        Expression::Identifier(name) => env
            .borrow()
            .get(name)
            .or_else(|| Builtin::lookup(name).map(Object::Builtin))
            .ok_or_else(|| EvalError::UnknownIdentifier(name.clone()).into()),
        Expression::Boolean(boolean) => Ok(Object::Boolean(*boolean)),
        Expression::Str(text) => Ok(Object::Str(text.clone())),
        Expression::Array(array) => Ok(Object::Array(eval_expressions(array, env)?)),
        Expression::Hash(pairs) => Ok(Object::Hash(eval_pairs(pairs, env)?)),
        Expression::Index { left, index } => {
            let left = eval_expression(left, env)?;
            let index = eval_expression(index, env)?;
            Ok(apply_index(left, index)?)
        }
        Expression::Prefix { operator, operand } => {
            let operand = eval_expression(operand, env)?;
            Ok(apply_prefix(*operator, operand)?)
        }
        Expression::Infix {
            left,
            operator,
            right,
        } => {
            let left = eval_expression(left, env)?;
            let right = eval_expression(right, env)?;
            Ok(apply_infix(*operator, left, right)?)
        }
        Expression::If {
            condition,
            consequence,
            alternative,
        } => {
            let condition = eval_expression(condition, env)?;
            if condition.is_truthy() {
                Ok(eval_block(consequence, env)?.unwrap_or(Object::Null))
            } else if let Some(alternative) = alternative {
                Ok(eval_block(alternative, env)?.unwrap_or(Object::Null))
            } else {
                Ok(Object::Null)
            }
        }
        Expression::Function { parameters, body } => Ok(Object::Function(Rc::new(Function {
            parameters: parameters.clone(),
            body: body.clone(),
            env: Rc::clone(env),
        }))),
        Expression::Call {
            function,
            arguments,
        } => eval_call(function, arguments, env),
        Expression::Macro { parameters, body } => Ok(Object::Macro(Rc::new(Function {
            parameters: parameters.clone(),
            body: body.clone(),
            env: Rc::clone(env),
        }))),
    }
}

fn eval_expressions(expressions: &[Expression], env: &Env) -> Result<Vec<Object>> {
    expressions
        .iter()
        .map(|expression| eval_expression(expression, env))
        .collect()
}

fn eval_pairs(pairs: &[(Expression, Expression)], env: &Env) -> Result<HashMap<HashKey, Object>> {
    pairs
        .iter()
        .map(|(key, value)| {
            let key = HashKey::try_from(eval_expression(key, env)?)
                .map_err(EvalError::UnsupportedHashKey)?;
            let value = eval_expression(value, env)?;
            Ok((key, value))
        })
        .collect()
}

fn eval_call(function: &Expression, arguments: &[Expression], env: &Env) -> Result<Object> {
    match function {
        Expression::Identifier(name) if name == "quote" => {
            return match arguments {
                [argument] => eval_quote(argument, env),
                _ => Err(EvalError::WrongArgumentCount {
                    expected: 1,
                    found: arguments.len(),
                }
                .into()),
            };
        }
        _ => {}
    }
    let function = eval_expression(function, env)?;
    let arguments = eval_expressions(arguments, env)?;

    match function {
        Object::Function(callee) => apply_function(&callee, arguments),
        Object::Builtin(builtin) => Ok(builtins::apply(builtin, &arguments)?),
        _ => Err(EvalError::ExpectedFunction { found: function }.into()),
    }
}

fn eval_quote(argument: &Expression, env: &Env) -> Result<Object> {
    let expression = ast::modify(argument.clone(), &mut |expression| {
        eval_unquote(expression, env)
    })?;
    Ok(Object::Quote(expression))
}

fn eval_unquote(expression: Expression, env: &Env) -> Result<Expression> {
    match &expression {
        Expression::Call {
            function,
            arguments,
        } if matches!(function.as_ref(), Expression::Identifier(name) if name == "unquote") => {
            match arguments.as_slice() {
                [argument] => {
                    let object = eval_expression(argument, env)?;
                    Ok(Expression::try_from(object).map_err(EvalError::UnsupportedUnquote)?)
                }
                _ => Err(EvalError::WrongArgumentCount {
                    expected: 1,
                    found: arguments.len(),
                }
                .into()),
            }
        }
        _ => Ok(expression),
    }
}

fn apply_index(left: Object, index: Object) -> Result<Object, EvalError> {
    match (left, index) {
        (Object::Array(array), Object::Integer(index)) => usize::try_from(index)
            .ok()
            .and_then(|i| array.get(i))
            .cloned()
            .ok_or(EvalError::IndexOutOfBounds(index)),
        (Object::Hash(map), index) => {
            let key = HashKey::try_from(index).map_err(EvalError::UnsupportedHashKey)?;
            Ok(map.get(&key).cloned().unwrap_or(Object::Null))
        }
        (left, index) => Err(EvalError::UnsupportedIndex { left, index }),
    }
}

fn apply_prefix(operator: PrefixOperator, operand: Object) -> Result<Object, EvalError> {
    match operator {
        PrefixOperator::Not => Ok(apply_not(&operand)),
        PrefixOperator::Neg => apply_neg(operand),
    }
}

fn apply_not(operand: &Object) -> Object {
    Object::Boolean(!operand.is_truthy())
}

fn apply_neg(operand: Object) -> Result<Object, EvalError> {
    match operand {
        Object::Integer(number) => match number.checked_neg() {
            Some(negated) => Ok(Object::Integer(negated)),
            None => Err(EvalError::PrefixOverflow {
                operator: PrefixOperator::Neg,
                operand: number,
            }),
        },
        _ => Err(EvalError::UnsupportedPrefixOperator {
            operator: PrefixOperator::Neg,
            operand,
        }),
    }
}

fn apply_infix(operator: InfixOperator, left: Object, right: Object) -> Result<Object, EvalError> {
    match (operator, left, right) {
        (operator, Object::Integer(left), Object::Integer(right)) => {
            apply_integer_infix(operator, left, right)
        }
        (InfixOperator::Add, Object::Str(left), Object::Str(right)) => {
            Ok(Object::Str(left + &right))
        }
        (InfixOperator::Eq, left, right) => Ok(Object::Boolean(left == right)),
        (InfixOperator::NotEq, left, right) => Ok(Object::Boolean(left != right)),
        (_, left, right) if mem::discriminant(&left) != mem::discriminant(&right) => {
            Err(EvalError::MismatchedTypes {
                left,
                operator,
                right,
            })
        }
        (_, left, right) => Err(EvalError::UnsupportedInfixOperator {
            left,
            operator,
            right,
        }),
    }
}

fn apply_integer_infix(
    operator: InfixOperator,
    left: i64,
    right: i64,
) -> Result<Object, EvalError> {
    let overflow = || EvalError::InfixOverflow {
        left,
        operator,
        right,
    };
    match operator {
        InfixOperator::Add => left
            .checked_add(right)
            .map(Object::Integer)
            .ok_or_else(overflow),
        InfixOperator::Sub => left
            .checked_sub(right)
            .map(Object::Integer)
            .ok_or_else(overflow),
        InfixOperator::Mul => left
            .checked_mul(right)
            .map(Object::Integer)
            .ok_or_else(overflow),
        InfixOperator::Div if right == 0 => Err(EvalError::DivisionByZero(left)),
        InfixOperator::Div => left
            .checked_div(right)
            .map(Object::Integer)
            .ok_or_else(overflow),
        InfixOperator::Gt => Ok(Object::Boolean(left > right)),
        InfixOperator::Lt => Ok(Object::Boolean(left < right)),
        InfixOperator::Eq => Ok(Object::Boolean(left == right)),
        InfixOperator::NotEq => Ok(Object::Boolean(left != right)),
    }
}

fn apply_function(callee: &Function, arguments: Vec<Object>) -> Result<Object> {
    let _depth = DepthGuard::enter()?;
    let Function {
        parameters,
        body,
        env: captured,
    } = callee;

    if parameters.len() != arguments.len() {
        return Err(EvalError::WrongArgumentCount {
            expected: parameters.len(),
            found: arguments.len(),
        }
        .into());
    }

    let inner = environment::new_enclosed(Rc::clone(captured));
    for (name, value) in parameters.iter().zip(arguments) {
        inner.borrow_mut().set(name, value);
    }
    match eval_block(body, &inner) {
        Ok(object) => Ok(object.unwrap_or(Object::Null)),
        Err(Unwind::Return(object)) => Ok(object),
        Err(unwind) => Err(unwind),
    }
}

/// Takes every top-level `let name = macro(…) { … };` out of `program` and
/// binds `name` to the macro in `macro_env`, so [`expand_macros`] can find
/// it. Everything else stays in the returned program, including bare macro
/// literals and macros defined in nested blocks. Run it before
/// [`expand_macros`] and [`eval`], with a `macro_env` kept separate from the
/// environment `eval` uses.
pub fn define_macros(program: Program, macro_env: &Env) -> Program {
    let mut statements = Vec::new();
    for statement in program.statements {
        match statement {
            Statement::Let {
                name,
                value: Expression::Macro { parameters, body },
            } => {
                let object = Object::Macro(Rc::new(Function {
                    parameters,
                    body,
                    env: Rc::clone(macro_env),
                }));
                macro_env.borrow_mut().set(&name, object);
            }
            other => statements.push(other),
        }
    }
    Program { statements }
}

/// Replaces every call of a macro defined in `macro_env` (see
/// [`define_macros`]) with the code it returns. The macro gets its arguments
/// unevaluated, as quotes, and must return a quote, whose expression takes
/// the call's place.
///
/// # Errors
///
/// Returns an [`EvalError`] if running a macro fails, e.g. on a wrong number
/// of arguments, or if a macro returns something other than a quote
/// ([`EvalError::ExpectedQuote`]). Expansion stops at the first error.
pub fn expand_macros(program: Program, macro_env: &Env) -> Result<Program, EvalError> {
    let mut modifier = |expression| match expand_macro(expression, macro_env) {
        Ok(expression) => Ok(expression),
        Err(Unwind::Error(error)) => Err(error),
        Err(Unwind::Return(_)) => unreachable!("apply_function catches return"),
    };
    ast::modify_block(program, &mut modifier)
}

fn expand_macro(expression: Expression, macro_env: &Env) -> Result<Expression> {
    let Expression::Call {
        function,
        arguments,
    } = &expression
    else {
        return Ok(expression);
    };
    let Some(macro_function) = lookup_macro(function, macro_env) else {
        return Ok(expression);
    };
    let quoted = arguments
        .iter()
        .map(|argument| Object::Quote(argument.clone()))
        .collect::<Vec<_>>();
    match apply_function(&macro_function, quoted)? {
        Object::Quote(expression) => Ok(expression),
        other => Err(EvalError::ExpectedQuote { found: other }.into()),
    }
}

fn lookup_macro(function: &Expression, macro_env: &Env) -> Option<Rc<Function>> {
    match function {
        Expression::Identifier(name) => match macro_env.borrow().get(name) {
            Some(Object::Macro(function)) => Some(function),
            _ => None,
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests;
