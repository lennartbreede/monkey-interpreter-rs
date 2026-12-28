use std::fmt;

use crate::display;

#[derive(Debug, PartialEq, Clone)]
pub enum Statement {
    Let { name: String, value: Expression },
    Return(Expression),
    Expression(Expression),
}

impl fmt::Display for Statement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Statement::Let { name, value } => write!(f, "let {name} = {value};"),
            Statement::Return(value) => write!(f, "return {value};"),
            Statement::Expression(expression) => write!(f, "{expression}"),
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum Expression {
    Integer(i64),
    Identifier(String),
    Boolean(bool),
    Str(String),
    Array(Vec<Expression>),
    Hash(Vec<(Expression, Expression)>),
    Index {
        left: Box<Expression>,
        index: Box<Expression>,
    },
    Prefix {
        operator: PrefixOperator,
        operand: Box<Expression>,
    },
    Infix {
        left: Box<Expression>,
        operator: InfixOperator,
        right: Box<Expression>,
    },
    If {
        condition: Box<Expression>,
        consequence: Block,
        alternative: Option<Block>,
    },
    Function {
        parameters: Vec<String>,
        body: Block,
    },
    Call {
        function: Box<Expression>,
        arguments: Vec<Expression>,
    },
    Macro {
        parameters: Vec<String>,
        body: Block,
    },
}

impl fmt::Display for Expression {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expression::Integer(number) => write!(f, "{number}"),
            Expression::Identifier(name) => write!(f, "{name}"),
            Expression::Boolean(boolean) => write!(f, "{boolean}"),
            Expression::Str(text) => write!(f, "\"{text}\""),
            Expression::Array(array) => write!(f, "[{}]", display::join(array)),
            Expression::Hash(pairs) => {
                let pairs = pairs.iter().map(|(key, value)| (key, value));
                write!(f, "{{{}}}", display::join_pairs(pairs))
            }
            Expression::Index { left, index } => write!(f, "({left}[{index}])"),
            Expression::Prefix { operator, operand } => write!(f, "({operator}{operand})"),
            Expression::Infix {
                left,
                operator,
                right,
            } => write!(f, "({left} {operator} {right})"),
            Expression::If {
                condition,
                consequence,
                alternative,
            } => {
                write!(f, "if {condition} {{ {consequence} }}")?;
                if let Some(alternative) = alternative {
                    write!(f, " else {{ {alternative} }}")?;
                }
                Ok(())
            }
            Expression::Function { parameters, body } => {
                write!(f, "fn({}) {body}", parameters.join(", "))
            }
            Expression::Call {
                function,
                arguments,
            } => {
                write!(f, "{function}({})", display::join(arguments))
            }
            Expression::Macro { parameters, body } => {
                write!(f, "macro({}) {body}", parameters.join(", "))
            }
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub struct Block {
    pub statements: Vec<Statement>,
}

impl fmt::Display for Block {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for statement in &self.statements {
            write!(f, "{statement}")?;
        }
        Ok(())
    }
}

/// A whole program: the top-level block. `eval` catches a top-level
/// `return`, `eval_block` passes it on to the enclosing function.
pub type Program = Block;

/// Rebuilds `expression` bottom-up: every sub-expression is modified first,
/// then the rebuilt expression itself is passed to `modifier`, whose result
/// takes its place. Macro expansion and `unquote` use this to replace calls
/// with new syntax.
///
/// # Errors
///
/// Returns the first error `modifier` returns; the rest of the expression is
/// not visited.
pub fn modify<F, E>(expression: Expression, modifier: &mut F) -> Result<Expression, E>
where
    F: FnMut(Expression) -> Result<Expression, E>,
{
    let rebuilt = match expression {
        leaf @ (Expression::Integer(_)
        | Expression::Identifier(_)
        | Expression::Boolean(_)
        | Expression::Str(_)) => leaf,
        Expression::Array(array) => Expression::Array(modify_all(array, modifier)?),
        Expression::Hash(pairs) => {
            let pairs = pairs
                .into_iter()
                .map(|(key, value)| {
                    let key = modify(key, modifier)?;
                    let value = modify(value, modifier)?;
                    Ok((key, value))
                })
                .collect::<Result<Vec<_>, _>>()?;
            Expression::Hash(pairs)
        }
        Expression::Index { left, index } => {
            let left = modify(*left, modifier)?;
            let index = modify(*index, modifier)?;
            Expression::Index {
                left: Box::new(left),
                index: Box::new(index),
            }
        }
        Expression::Prefix { operator, operand } => {
            let operand = modify(*operand, modifier)?;
            Expression::Prefix {
                operator,
                operand: Box::new(operand),
            }
        }
        Expression::Infix {
            left,
            operator,
            right,
        } => {
            let left = modify(*left, modifier)?;
            let right = modify(*right, modifier)?;
            Expression::Infix {
                left: Box::new(left),
                operator,
                right: Box::new(right),
            }
        }
        Expression::If {
            condition,
            consequence,
            alternative,
        } => {
            let condition = modify(*condition, modifier)?;
            let consequence = modify_block(consequence, modifier)?;
            let alternative = alternative
                .map(|alternative| modify_block(alternative, modifier))
                .transpose()?;
            Expression::If {
                condition: Box::new(condition),
                consequence,
                alternative,
            }
        }
        Expression::Function { parameters, body } => {
            let body = modify_block(body, modifier)?;
            Expression::Function { parameters, body }
        }
        Expression::Call {
            function,
            arguments,
        } => {
            let function = modify(*function, modifier)?;
            let arguments = modify_all(arguments, modifier)?;
            Expression::Call {
                function: Box::new(function),
                arguments,
            }
        }
        Expression::Macro { parameters, body } => {
            let body = modify_block(body, modifier)?;
            Expression::Macro { parameters, body }
        }
    };
    modifier(rebuilt)
}

fn modify_all<F, E>(expressions: Vec<Expression>, modifier: &mut F) -> Result<Vec<Expression>, E>
where
    F: FnMut(Expression) -> Result<Expression, E>,
{
    expressions
        .into_iter()
        .map(|expression| modify(expression, modifier))
        .collect()
}

/// Like [`modify`], for every expression in every statement of `block`
/// (and so of a whole [`Program`]). Statements themselves are only walked,
/// never passed to `modifier`.
///
/// # Errors
///
/// Returns the first error `modifier` returns; the remaining statements are
/// not visited.
pub fn modify_block<F, E>(block: Block, modifier: &mut F) -> Result<Block, E>
where
    F: FnMut(Expression) -> Result<Expression, E>,
{
    let statements = block
        .statements
        .into_iter()
        .map(|statement| modify_statement(statement, modifier))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Block { statements })
}

fn modify_statement<F, E>(statement: Statement, modifier: &mut F) -> Result<Statement, E>
where
    F: FnMut(Expression) -> Result<Expression, E>,
{
    match statement {
        Statement::Let { name, value } => Ok(Statement::Let {
            name,
            value: modify(value, modifier)?,
        }),
        Statement::Return(value) => Ok(Statement::Return(modify(value, modifier)?)),
        Statement::Expression(expression) => {
            Ok(Statement::Expression(modify(expression, modifier)?))
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrefixOperator {
    Neg,
    Not,
}

impl fmt::Display for PrefixOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            PrefixOperator::Neg => "-",
            PrefixOperator::Not => "!",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InfixOperator {
    Add,
    Sub,
    Mul,
    Div,
    Gt,
    Lt,
    Eq,
    NotEq,
}

impl fmt::Display for InfixOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            InfixOperator::Add => "+",
            InfixOperator::Sub => "-",
            InfixOperator::Mul => "*",
            InfixOperator::Div => "/",
            InfixOperator::Gt => ">",
            InfixOperator::Lt => "<",
            InfixOperator::Eq => "==",
            InfixOperator::NotEq => "!=",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;
    use crate::parser::Parser;

    #[track_caller]
    fn parse(input: &str) -> Program {
        match Parser::new(Lexer::new(input)).parse_program() {
            Ok(program) => program,
            Err(errors) => panic!("input: {input}\nexpected no parse errors, got: {errors:?}"),
        }
    }

    /// Turns every `1` into `2` and fails on `3`.
    fn turn_one_into_two(expression: Expression) -> Result<Expression, &'static str> {
        match expression {
            Expression::Integer(1) => Ok(Expression::Integer(2)),
            Expression::Integer(3) => Err("three"),
            other => Ok(other),
        }
    }

    #[track_caller]
    fn assert_modifies(cases: &[(&str, &str)]) {
        for &(input, expected) in cases {
            let modified = modify_block(parse(input), &mut turn_one_into_two);
            assert_eq!(modified, Ok(parse(expected)), "input: {input}");
        }
    }

    #[track_caller]
    fn assert_modify_errors(cases: &[(&str, &str)]) {
        for &(input, expected) in cases {
            let modified = modify_block(parse(input), &mut turn_one_into_two);
            assert_eq!(modified, Err(expected), "input: {input}");
        }
    }

    #[test]
    fn modify() {
        assert_modifies(&[
            ("1", "2"),
            ("x", "x"),
            ("true", "true"),
            (r#""a""#, r#""a""#),
            ("[1, 1]", "[2, 2]"),
            ("{1: 1}", "{2: 2}"),
            ("[1][1]", "[2][2]"),
            ("-1", "-2"),
            ("1 + 1", "2 + 2"),
            ("if (1) { 1 }", "if (2) { 2 }"),
            ("if (1) { 1 } else { 1 }", "if (2) { 2 } else { 2 }"),
            ("fn(x) { 1 }", "fn(x) { 2 }"),
            ("macro(x) { 1 }", "macro(x) { 2 }"),
            ("fn() { 1 }(1)", "fn() { 2 }(2)"),
            ("let x = 1;", "let x = 2;"),
            ("return 1;", "return 2;"),
            ("1; 1", "2; 2"),
        ]);
        assert_modify_errors(&[
            ("3", "three"),
            ("[1, 3]", "three"),
            ("{1: 3}", "three"),
            ("f(3)", "three"),
            ("if (true) { return 3; }", "three"),
            ("let x = fn() { 3 };", "three"),
            ("1; 3", "three"),
        ]);
    }

    #[test]
    fn display() {
        let program = Program {
            statements: vec![Statement::Let {
                name: "myVar".to_string(),
                value: Expression::Identifier("anotherVar".to_string()),
            }],
        };
        assert_eq!(program.to_string(), "let myVar = anotherVar;");

        let cases = [
            ("let x = 5;", "let x = 5;"),
            ("return x;", "return x;"),
            ("-a", "(-a)"),
            ("if (x < y) { x }", "if (x < y) { x }"),
            ("if (x < y) { x } else { y }", "if (x < y) { x } else { y }"),
            ("fn(x, y) { x + y; }", "fn(x, y) (x + y)"),
            ("macro(x, y) { x + y; }", "macro(x, y) (x + y)"),
            ("add(1, 2 * 3)", "add(1, (2 * 3))"),
            (r#"[1, "a"]"#, r#"[1, "a"]"#),
            (r#"{"a": a}"#, r#"{"a": a}"#),
            (r#""a" + "b""#, r#"("a" + "b")"#),
            ("a[0]", "(a[0])"),
        ];
        for (input, expected) in cases {
            let program = Parser::new(Lexer::new(input))
                .parse_program()
                .expect("this program should parse without errors");
            assert_eq!(program.to_string(), expected, "input: {input}");
        }
    }
}
