use std::collections::HashMap;
use std::fmt;
use std::mem;
use std::rc::Rc;

use crate::ast::{Block, Expression, InfixOperator, PrefixOperator, Program, Statement};
use crate::environment::{self, Env};
use crate::object::{Builtin, Function, HashKey, Object};

mod builtins;

#[derive(Debug, PartialEq)]
pub enum EvalError {
    MismatchedTypes {
        left: Object,
        operator: InfixOperator,
        right: Object,
    },
    UnsupportedPrefixOperator {
        operator: PrefixOperator,
        operand: Object,
    },
    UnsupportedInfixOperator {
        left: Object,
        operator: InfixOperator,
        right: Object,
    },
    UnknownIdentifier(String),
    ExpectedFunction {
        found: Object,
    },
    WrongArgumentCount {
        expected: usize,
        found: usize,
    },
    UnsupportedArgument {
        builtin: Builtin,
        found: Object,
    },
    IndexOutOfBounds(i64),
    UnsupportedIndex {
        left: Object,
        index: Object,
    },
    UnsupportedHashKey(Object),
}

impl fmt::Display for EvalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EvalError::MismatchedTypes {
                left,
                operator,
                right,
            } => write!(
                f,
                "mismatched types: `{}` {operator} `{}`",
                left.type_name(),
                right.type_name()
            ),
            EvalError::UnsupportedPrefixOperator { operator, operand } => {
                write!(
                    f,
                    "cannot apply unary operator `{operator}` to `{}`",
                    operand.type_name()
                )
            }
            EvalError::UnsupportedInfixOperator {
                left,
                operator,
                right,
            } => write!(
                f,
                "cannot apply binary operator `{operator}` to `{}` and `{}`",
                left.type_name(),
                right.type_name()
            ),
            EvalError::UnknownIdentifier(ident) => write!(f, "cannot find `{ident}` in this scope"),
            EvalError::ExpectedFunction { found } => {
                write!(f, "expected function, found `{}`", found.type_name())
            }
            EvalError::WrongArgumentCount { expected, found } => {
                let suffix = if *expected == 1 { "" } else { "s" };
                write!(f, "expected {expected} argument{suffix}, found {found}")
            }
            EvalError::UnsupportedArgument { builtin, found } => {
                write!(
                    f,
                    "argument to `{}` not supported, found `{}`",
                    builtin.name(),
                    found.type_name(),
                )
            }
            EvalError::IndexOutOfBounds(index) => write!(f, "index `{index}` out of bounds"),
            EvalError::UnsupportedIndex { left, index } => {
                write!(
                    f,
                    "cannot index `{}` with `{}`",
                    left.type_name(),
                    index.type_name()
                )
            }
            EvalError::UnsupportedHashKey(object) => {
                write!(f, "hash key not supported, found `{}`", object.type_name())
            }
        }
    }
}

impl std::error::Error for EvalError {}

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

type Result<T> = std::result::Result<T, Unwind>;

/// Evaluates `program` in `env` and returns the value of its last statement.
///
/// Bindings made by `let` stay in `env`, so the REPL can pass the same
/// environment for every line. A top-level `return` ends the program early
/// with its value. An empty program, or one ending in `let`, gives
/// [`Object::Null`].
///
/// # Errors
///
/// Returns an [`EvalError`] if evaluation fails, e.g. on a type mismatch, an
/// unknown operator, an undefined identifier, or a call of something that is
/// not a function. Evaluation stops at the first error.
pub fn eval(program: &Program, env: &Env) -> std::result::Result<Object, EvalError> {
    let mut result = Object::Null;
    for statement in &program.statements {
        result = match eval_statement(statement, env) {
            Ok(object) => object,
            Err(Unwind::Return(object)) => return Ok(object),
            Err(Unwind::Error(eval_error)) => return Err(eval_error),
        };
    }
    Ok(result)
}

fn eval_block(block: &Block, env: &Env) -> Result<Object> {
    let mut result = Object::Null;
    for statement in &block.statements {
        result = eval_statement(statement, env)?;
    }
    Ok(result)
}

fn eval_statement(statement: &Statement, env: &Env) -> Result<Object> {
    match statement {
        Statement::Let { name, value } => {
            let value = eval_expression(value, env)?;
            env.borrow_mut().set(name, value);
            Ok(Object::Null)
        }
        Statement::Return(value) => {
            let value = eval_expression(value, env)?;
            Err(Unwind::Return(value))
        }
        Statement::Expression(expression) => eval_expression(expression, env),
    }
}

fn eval_expression(expression: &Expression, env: &Env) -> Result<Object> {
    match expression {
        Expression::Integer(number) => Ok(Object::Integer(*number)),
        Expression::Boolean(boolean) => Ok(Object::Boolean(*boolean)),
        Expression::Str(text) => Ok(Object::Str(text.clone())),
        Expression::Identifier(name) => env
            .borrow()
            .get(name)
            .or_else(|| Builtin::lookup(name).map(Object::Builtin))
            .ok_or_else(|| EvalError::UnknownIdentifier(name.clone()).into()),
        Expression::Array(array) => Ok(Object::Array(eval_expressions(array, env)?)),
        Expression::Hash(pairs) => Ok(Object::Hash(eval_pairs(pairs, env)?)),
        Expression::Index { left, index } => {
            let left = eval_expression(left, env)?;
            let index = eval_expression(index, env)?;
            match (left, index) {
                (Object::Array(array), Object::Integer(index)) => usize::try_from(index)
                    .ok()
                    .and_then(|i| array.get(i))
                    .cloned()
                    .ok_or_else(|| EvalError::IndexOutOfBounds(index).into()),
                (Object::Hash(map), index) => {
                    let key = HashKey::try_from(index).map_err(EvalError::UnsupportedHashKey)?;
                    Ok(map.get(&key).cloned().unwrap_or(Object::Null))
                }
                (left, index) => Err(EvalError::UnsupportedIndex { left, index }.into()),
            }
        }
        Expression::Prefix { operator, operand } => {
            let operand = eval_expression(operand, env)?;
            match operator {
                PrefixOperator::Not => Ok(apply_not(&operand)),
                PrefixOperator::Neg => Ok(apply_neg(operand)?),
            }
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
                eval_block(consequence, env)
            } else if let Some(alternative) = alternative {
                eval_block(alternative, env)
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
        } => {
            let function = eval_expression(function, env)?;
            let arguments = eval_expressions(arguments, env)?;

            let callee = match function {
                Object::Function(callee) => callee,
                Object::Builtin(builtin) => return Ok(builtins::apply(builtin, &arguments)?),
                _ => return Err(EvalError::ExpectedFunction { found: function }.into()),
            };

            let Function {
                parameters,
                body,
                env: captured,
            } = &*callee;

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
                Err(Unwind::Return(object)) => Ok(object),
                other => other,
            }
        }
    }
}

fn eval_expressions(expressions: &[Expression], env: &Env) -> Result<Vec<Object>> {
    expressions
        .iter()
        .map(|e| eval_expression(e, env))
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

fn apply_not(operand: &Object) -> Object {
    Object::Boolean(!operand.is_truthy())
}

fn apply_neg(operand: Object) -> std::result::Result<Object, EvalError> {
    match operand {
        Object::Integer(number) => Ok(Object::Integer(-number)),
        _ => Err(EvalError::UnsupportedPrefixOperator {
            operator: PrefixOperator::Neg,
            operand,
        }),
    }
}

fn apply_infix(
    operator: InfixOperator,
    left: Object,
    right: Object,
) -> std::result::Result<Object, EvalError> {
    match (operator, left, right) {
        (operator, Object::Integer(left), Object::Integer(right)) => {
            Ok(apply_integer_infix(operator, left, right))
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

fn apply_integer_infix(operator: InfixOperator, left: i64, right: i64) -> Object {
    match operator {
        InfixOperator::Add => Object::Integer(left + right),
        InfixOperator::Sub => Object::Integer(left - right),
        InfixOperator::Mul => Object::Integer(left * right),
        InfixOperator::Div => Object::Integer(left / right),
        InfixOperator::Gt => Object::Boolean(left > right),
        InfixOperator::Lt => Object::Boolean(left < right),
        InfixOperator::Eq => Object::Boolean(left == right),
        InfixOperator::NotEq => Object::Boolean(left != right),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;
    use crate::parser::Parser;

    fn try_eval_input_with_env(input: &str, env: &Env) -> std::result::Result<Object, EvalError> {
        let lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer);
        let program = parser
            .parse_program()
            .expect("this program should parse without errors");
        eval(&program, env)
    }

    fn try_eval_input(input: &str) -> std::result::Result<Object, EvalError> {
        let env = environment::new_shared();
        try_eval_input_with_env(input, &env)
    }

    fn eval_input_with_env(input: &str, env: &Env) -> Object {
        try_eval_input_with_env(input, env).expect("this program should evaluate without errors")
    }

    fn eval_input(input: &str) -> Object {
        try_eval_input(input).expect("this program should evaluate without errors")
    }

    fn int(number: i64) -> Object {
        Object::Integer(number)
    }

    fn boolean(boolean: bool) -> Object {
        Object::Boolean(boolean)
    }

    fn string(text: &str) -> Object {
        Object::Str(text.to_string())
    }

    fn null() -> Object {
        Object::Null
    }

    fn array(values: &[Object]) -> Object {
        Object::Array(values.to_vec())
    }

    fn mismatched_types(
        left: Object,
        operator: InfixOperator,
        right: Object,
    ) -> std::result::Result<Object, EvalError> {
        Err(EvalError::MismatchedTypes {
            left,
            operator,
            right,
        })
    }

    fn unsupported_prefix_operator(
        operator: PrefixOperator,
        operand: Object,
    ) -> std::result::Result<Object, EvalError> {
        Err(EvalError::UnsupportedPrefixOperator { operator, operand })
    }

    fn unsupported_infix_operator(
        left: Object,
        operator: InfixOperator,
        right: Object,
    ) -> std::result::Result<Object, EvalError> {
        Err(EvalError::UnsupportedInfixOperator {
            left,
            operator,
            right,
        })
    }

    fn wrong_argument_count(
        expected: usize,
        found: usize,
    ) -> std::result::Result<Object, EvalError> {
        Err(EvalError::WrongArgumentCount { expected, found })
    }

    #[test]
    fn integer_expressions() {
        let cases = [
            ("5", int(5)),
            ("10", int(10)),
            ("-5", int(-5)),
            ("-10", int(-10)),
            ("5 + 5 + 5 + 5 - 10", int(10)),
            ("2 * 2 * 2 * 2 * 2", int(32)),
            ("-50 + 100 + -50", int(0)),
            ("5 * 2 + 10", int(20)),
            ("5 + 2 * 10", int(25)),
            ("20 + 2 * -10", int(0)),
            ("50 / 2 * 2 + 10", int(60)),
            ("2 * (5 + 10)", int(30)),
            ("3 * 3 * 3 + 10", int(37)),
            ("3 * (3 * 3) + 10", int(37)),
            ("(5 + 10 * 2 + 15 / 3) * 2 + -10", int(50)),
        ];
        for (input, expected) in cases {
            assert_eq!(eval_input(input), expected, "input: {input}");
        }
    }

    #[test]
    fn boolean_expressions() {
        let cases = [
            ("true", boolean(true)),
            ("false", boolean(false)),
            ("1 < 2", boolean(true)),
            ("1 > 2", boolean(false)),
            ("1 < 1", boolean(false)),
            ("1 > 1", boolean(false)),
            ("1 == 1", boolean(true)),
            ("1 != 1", boolean(false)),
            ("1 == 2", boolean(false)),
            ("1 != 2", boolean(true)),
            ("true == true", boolean(true)),
            ("false == false", boolean(true)),
            ("true == false", boolean(false)),
            ("true != false", boolean(true)),
            ("false != true", boolean(true)),
            ("(1 < 2) == true", boolean(true)),
            ("(1 < 2) == false", boolean(false)),
            ("(1 > 2) == true", boolean(false)),
            ("(1 > 2) == false", boolean(true)),
            // Not in the book: strings compare by value (the book has no == for strings)
            (r#""a" == "a""#, boolean(true)),
            (r#""a" == "b""#, boolean(false)),
            (r#""a" != "a""#, boolean(false)),
            (r#""a" != "b""#, boolean(true)),
            // Not in the book: arrays compare by value
            ("[1, 2, 3] == [1, 2, 3]", boolean(true)),
            ("[1, 2, 3] == [2, 3]", boolean(false)),
            ("[1, 2, 3] != [1, 2, 3]", boolean(false)),
            ("[1, 2, 3] != [2, 3]", boolean(true)),
        ];
        for (input, expected) in cases {
            assert_eq!(eval_input(input), expected, "input: {input}");
        }
    }

    #[test]
    fn string_expressions() {
        let input = r#""Hello World!""#;
        assert_eq!(eval_input(input), string("Hello World!"))
    }

    #[test]
    fn string_concatenation() {
        let input = r#""Hello" + " " + "World!""#;
        assert_eq!(eval_input(input), string("Hello World!"))
    }

    #[test]
    fn not_operator() {
        let cases = [
            ("!true", boolean(false)),
            ("!false", boolean(true)),
            ("!5", boolean(false)),
            ("!!true", boolean(true)),
            ("!!false", boolean(false)),
            ("!!5", boolean(true)),
        ];
        for (input, expected) in cases {
            assert_eq!(eval_input(input), expected, "input: {input}");
        }
    }

    #[test]
    fn if_else_expressions() {
        let cases = [
            ("if (true) { 10 }", int(10)),
            ("if (false) { 10 }", null()),
            ("if (1) { 10 }", int(10)),
            ("if (1 < 2) { 10 }", int(10)),
            ("if (1 > 2) { 10 }", null()),
            ("if (1 > 2) { 10 } else { 20 }", int(20)),
            ("if (1 < 2) { 10 } else { 20 }", int(10)),
        ];
        for (input, expected) in cases {
            assert_eq!(eval_input(input), expected, "input: {input}");
        }
    }

    #[test]
    fn return_statements() {
        let cases = [
            ("return 10;", int(10)),
            ("return 10; 9;", int(10)),
            ("return 2 * 5; 9;", int(10)),
            ("9; return 2 * 5; 9;", int(10)),
            (
                "if (10 > 1) {
  if (10 > 1) {
    return 10;
  }
  return 1;
}",
                int(10),
            ),
        ];
        for (input, expected) in cases {
            assert_eq!(eval_input(input), expected, "input: {input}");
        }
    }

    #[test]
    fn let_statements() {
        let cases = [
            ("let a = 5; a;", int(5)),
            ("let a = 5 * 5; a;", int(25)),
            ("let a = 5; let b = a; b;", int(5)),
            ("let a = 5; let b = a; let c = a + b + 5; c;", int(15)),
        ];
        for (input, expected) in cases {
            assert_eq!(eval_input(input), expected, "input: {input}");
        }
    }

    #[test]
    fn function_object() {
        let env = environment::new_shared();
        let Object::Function(function) = eval_input_with_env("fn(x) { x + 2; };", &env) else {
            panic!("this program should evaluate to a function");
        };

        assert_eq!(function.parameters, ["x"]);
        assert_eq!(
            function.body,
            Block {
                statements: vec![Statement::Expression(Expression::Infix {
                    left: Box::new(Expression::Identifier("x".to_string())),
                    operator: InfixOperator::Add,
                    right: Box::new(Expression::Integer(2)),
                })],
            }
        );
        assert!(
            Rc::ptr_eq(&function.env, &env),
            "the function should capture the environment it was created in"
        );
    }

    // Not in the book: functions compare by identity, so a function equals
    // itself (and its copies), but never another function, even an identical
    // one.
    #[test]
    fn function_equality() {
        let cases = [
            ("let a = fn() {}; a == a", boolean(true)),
            ("let a = fn() {}; let b = a; a == b", boolean(true)),
            ("let a = fn() {}; let b = fn() {}; a == b", boolean(false)),
            ("let a = fn() {}; let b = fn() {}; a != b", boolean(true)),
            ("fn() {} == fn() {}", boolean(false)),
        ];
        for (input, expected) in cases {
            assert_eq!(eval_input(input), expected, "input: {input}");
        }
    }

    // Matches the book: `==` and `!=` on values of different types give
    // `false` and `true` instead of an error (previously `MismatchedTypes`),
    // so a possibly-`null` value can be compared. Every other operator still
    // rejects mixed types (see `error_handling`).
    #[test]
    fn equality_across_types() {
        let cases = [
            ("1 == true", boolean(false)),
            ("1 != true", boolean(true)),
            (r#""1" == 1"#, boolean(false)),
            (r#"{"a": 1}["b"] == 1"#, boolean(false)),
            ("first([]) != 0", boolean(true)),
            ("len == fn(x) { x }", boolean(false)),
            ("[1] == {1: 1}", boolean(false)),
        ];
        for (input, expected) in cases {
            assert_eq!(eval_input(input), expected, "input: {input}");
        }
    }

    #[test]
    fn function_application() {
        let cases = [
            ("let identity = fn(x) { x; }; identity(5);", int(5)),
            ("let identity = fn(x) { return x; }; identity(5);", int(5)),
            ("let double = fn(x) { x * 2; }; double(5);", int(10)),
            ("let add = fn(x, y) { x + y; }; add(5, 5);", int(10)),
            (
                "let add = fn(x, y) { x + y; }; add(5 + 5, add(5, 5));",
                int(20),
            ),
            ("fn(x) { x; }(5)", int(5)),
            // Not in the book: arguments must be evaluated in the caller's
            // environment, not in the callee's.
            (
                "let f = fn(a) { a; }; let g = fn(b) { f(b); }; g(5);",
                int(5),
            ),
        ];
        for (input, expected) in cases {
            assert_eq!(eval_input(input), expected, "input: {input}");
        }
    }

    #[test]
    fn closures() {
        let input = "let newAdder = fn(x) {
  fn(y) { x + y };
};

let addTwo = newAdder(2);
addTwo(2);";
        assert_eq!(eval_input(input), int(4));
    }

    #[test]
    fn array_expressions() {
        let cases = [("[1, 2 * 2, 3 + 3]", array(&[int(1), int(4), int(6)]))];
        for (input, expected) in cases {
            assert_eq!(eval_input(input), expected, "input: {input}");
        }
    }

    // Not in the book: strings display with quotes, so `1` and `"1"` differ.
    #[test]
    fn display_strings_with_quotes() {
        let cases = [
            (r#""hello""#, r#""hello""#),
            (r#"[1, "1"]"#, r#"[1, "1"]"#),
            (r#"{"a": "b"}"#, r#"{"a": "b"}"#),
        ];
        for (input, expected) in cases {
            assert_eq!(eval_input(input).to_string(), expected, "input: {input}");
        }
    }

    #[test]
    fn array_index() {
        let cases = [
            ("[1, 2, 3][0]", Ok(int(1))),
            ("[1, 2, 3][1]", Ok(int(2))),
            ("[1, 2, 3][2]", Ok(int(3))),
            ("let i = 0; [1][i];", Ok(int(1))),
            ("[1, 2, 3][1 + 1];", Ok(int(3))),
            ("let myArray = [1, 2, 3]; myArray[2];", Ok(int(3))),
            (
                "let myArray = [1, 2, 3]; myArray[0] + myArray[1] + myArray[2];",
                Ok(int(6)),
            ),
            (
                "let myArray = [1, 2, 3]; let i = myArray[0]; myArray[i]",
                Ok(int(2)),
            ),
            ("[1, 2, 3][3]", Err(EvalError::IndexOutOfBounds(3))),
            ("[1, 2, 3][-1]", Err(EvalError::IndexOutOfBounds(-1))),
        ];
        for (input, expected) in cases {
            assert_eq!(try_eval_input(input), expected, "input: {input}");
        }
    }

    #[test]
    fn hash_literals() {
        let input = r#"
            let two = "two";
            {
                "one": 10 - 9,
                two: 1 + 1,
                "thr" + "ee": 6 / 2,
                4: 4,
                true: 5,
                false: 6
            }
        "#;
        let expected = Object::Hash(HashMap::from([
            (HashKey::Str("one".to_string()), int(1)),
            (HashKey::Str("two".to_string()), int(2)),
            (HashKey::Str("three".to_string()), int(3)),
            (HashKey::Integer(4), int(4)),
            (HashKey::Boolean(true), int(5)),
            (HashKey::Boolean(false), int(6)),
        ]));
        assert_eq!(eval_input(input), expected);
    }

    #[test]
    fn hash_index() {
        let cases = [
            (r#"{"foo": 5}["foo"]"#, int(5)),
            (r#"{"foo": 5}["bar"]"#, null()),
            (r#"let key = "foo"; {"foo": 5}[key]"#, int(5)),
            (r#"{}["foo"]"#, null()),
            ("{5: 5}[5]", int(5)),
            ("{true: 5}[true]", int(5)),
            ("{false: 5}[false]", int(5)),
        ];
        for (input, expected) in cases {
            assert_eq!(eval_input(input), expected, "input: {input}");
        }
    }

    #[test]
    fn builtins() {
        let cases = [
            (r#"len("")"#, Ok(int(0))),
            (r#"len("four")"#, Ok(int(4))),
            (r#"len("hello world")"#, Ok(int(11))),
            (
                r"len(1)",
                Err(EvalError::UnsupportedArgument {
                    builtin: Builtin::Len,
                    found: int(1),
                }),
            ),
            (r#"len("one", "two")"#, wrong_argument_count(1, 2)),
            ("len([1, 2, 3])", Ok(int(3))),
            ("len([])", Ok(int(0))),
            ("first([1, 2, 3])", Ok(int(1))),
            ("first([])", Ok(null())),
            (
                "first(1)",
                Err(EvalError::UnsupportedArgument {
                    builtin: Builtin::First,
                    found: int(1),
                }),
            ),
            ("last([1, 2, 3])", Ok(int(3))),
            ("last([])", Ok(null())),
            (
                "last(1)",
                Err(EvalError::UnsupportedArgument {
                    builtin: Builtin::Last,
                    found: int(1),
                }),
            ),
            ("rest([1, 2, 3])", Ok(array(&[int(2), int(3)]))),
            ("rest([])", Ok(null())),
            ("push([], 1)", Ok(array(&[int(1)]))),
            (r#"puts("hello", "world!")"#, Ok(null())),
            (
                "push(1, 1)",
                Err(EvalError::UnsupportedArgument {
                    builtin: Builtin::Push,
                    found: int(1),
                }),
            ),
        ];
        for (input, expected) in cases {
            assert_eq!(try_eval_input(input), expected, "input: {input}");
        }
    }

    // From the book's REPL examples, not its tests.
    #[test]
    fn array_builtins_in_monkey() {
        let rest_chain = "let a = [1, 2, 3, 4];";
        let map = "
            let map = fn(arr, f) {
                let iter = fn(arr, accumulated) {
                    if (len(arr) == 0) {
                        accumulated
                    } else {
                        iter(rest(arr), push(accumulated, f(first(arr))));
                    }
                };
                iter(arr, []);
            };
        ";
        let reduce = "
            let reduce = fn(arr, initial, f) {
                let iter = fn(arr, result) {
                    if (len(arr) == 0) {
                        result
                    } else {
                        iter(rest(arr), f(result, first(arr)));
                    }
                };
                iter(arr, initial);
            };
            let sum = fn(arr) {
                reduce(arr, 0, fn(initial, el) { initial + el });
            };
        ";
        let cases = [
            (
                format!("{rest_chain} rest(a)"),
                array(&[int(2), int(3), int(4)]),
            ),
            (
                format!("{rest_chain} rest(rest(a))"),
                array(&[int(3), int(4)]),
            ),
            (
                format!("{rest_chain} rest(rest(rest(a)))"),
                array(&[int(4)]),
            ),
            (
                format!("{rest_chain} rest(rest(rest(rest(a))))"),
                array(&[]),
            ),
            (
                format!("{map} let double = fn(x) {{ x * 2 }}; map([1, 2, 3, 4], double);"),
                array(&[int(2), int(4), int(6), int(8)]),
            ),
            (format!("{reduce} sum([1, 2, 3, 4, 5]);"), int(15)),
        ];
        for (input, expected) in cases {
            assert_eq!(eval_input(&input), expected, "input: {input}");
        }
    }

    #[test]
    fn error_handling() {
        let cases = [
            (
                "5 + true;",
                mismatched_types(int(5), InfixOperator::Add, boolean(true)),
            ),
            (
                "5 + true; 5;",
                mismatched_types(int(5), InfixOperator::Add, boolean(true)),
            ),
            (
                "-true",
                unsupported_prefix_operator(PrefixOperator::Neg, boolean(true)),
            ),
            (
                "true + false;",
                unsupported_infix_operator(boolean(true), InfixOperator::Add, boolean(false)),
            ),
            (
                "5; true + false; 5",
                unsupported_infix_operator(boolean(true), InfixOperator::Add, boolean(false)),
            ),
            (
                "if (10 > 1) { true + false; }",
                unsupported_infix_operator(boolean(true), InfixOperator::Add, boolean(false)),
            ),
            (
                "if (10 > 1) {
  if (10 > 1) {
    return true + false;
  }
  return 1;
}",
                unsupported_infix_operator(boolean(true), InfixOperator::Add, boolean(false)),
            ),
            (
                "foobar",
                Err(EvalError::UnknownIdentifier("foobar".to_string())),
            ),
            // Not in the book: the book doesn't check the number of
            // arguments.
            ("fn(x) { x; }()", wrong_argument_count(1, 0)),
            ("fn(x) { x; }(42, 27)", wrong_argument_count(1, 2)),
            ("fn() { 42; }(27)", wrong_argument_count(0, 1)),
            ("fn(a, b) { a + b; }(42)", wrong_argument_count(2, 1)),
            (
                "fn(a, b) { a + b; }(42, 27, 351)",
                wrong_argument_count(2, 3),
            ),
            (
                r#""Hello" - "World""#,
                unsupported_infix_operator(string("Hello"), InfixOperator::Sub, string("World")),
            ),
            (
                "1[0]",
                Err(EvalError::UnsupportedIndex {
                    left: int(1),
                    index: int(0),
                }),
            ),
            (
                r#"[1]["a"]"#,
                Err(EvalError::UnsupportedIndex {
                    left: Object::Array(vec![int(1)]),
                    index: string("a"),
                }),
            ),
        ];
        for (input, expected) in cases {
            assert_eq!(try_eval_input(input), expected, "input: {input}");
        }

        // Functions compare by identity, so match on the variant instead.
        let result = try_eval_input(r#"{"name": "Monkey"}[fn(x) { x }];"#);
        assert!(
            matches!(
                result,
                Err(EvalError::UnsupportedHashKey(Object::Function(_)))
            ),
            "got: {result:?}"
        );
    }
}
