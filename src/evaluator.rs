use crate::ast::{Expression, PrefixOperator, Program, Statement};
use crate::object::Object;

#[derive(Debug)]
pub enum EvalError {}

type Result<T> = std::result::Result<T, EvalError>;

pub fn eval(program: &Program) -> Result<Object> {
    eval_statements(&program.statements)
}

fn eval_statements(statements: &[Statement]) -> Result<Object> {
    let mut result = Object::Null;
    for statement in statements {
        result = eval_statement(statement)?;
    }
    Ok(result)
}

fn eval_statement(statement: &Statement) -> Result<Object> {
    match statement {
        Statement::Let { name: _, value: _ } => todo!(),
        Statement::Return(_) => todo!(),
        Statement::Expression(expression) => eval_expression(expression),
    }
}

fn eval_expression(expression: &Expression) -> Result<Object> {
    match expression {
        Expression::Integer(number) => Ok(Object::Integer(*number)),
        Expression::Boolean(boolean) => Ok(Object::Boolean(*boolean)),
        Expression::Identifier(_) => todo!(),
        Expression::Prefix { operator, operand } => {
            let operand = eval_expression(operand)?;
            match operator {
                PrefixOperator::Not => Ok(apply_not(operand)),
                PrefixOperator::Neg => Ok(apply_neg(operand)),
            }
        }
        Expression::Infix {
            left: _,
            operator: _,
            right: _,
        } => todo!(),
        Expression::If {
            condition: _,
            consequence: _,
            alternative: _,
        } => todo!(),
        Expression::Function {
            parameters: _,
            body: _,
        } => todo!(),
        Expression::Call {
            function: _,
            arguments: _,
        } => todo!(),
    }
}

fn apply_not(operand: Object) -> Object {
    match operand {
        Object::Integer(_) => Object::Boolean(false),
        Object::Boolean(boolean) => Object::Boolean(!boolean),
        Object::Null => Object::Boolean(true),
    }
}

fn apply_neg(operand: Object) -> Object {
    match operand {
        Object::Integer(number) => Object::Integer(-number),
        _ => Object::Null,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;
    use crate::parser::Parser;

    fn eval_input(input: &str) -> Object {
        let lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer);
        let program = parser
            .parse_program()
            .expect("this program should parse without errors");
        eval(&program).expect("this program should evaluate without errors")
    }

    fn integer(number: i64) -> Object {
        Object::Integer(number)
    }

    fn boolean(boolean: bool) -> Object {
        Object::Boolean(boolean)
    }

    #[test]
    fn integer_expressions() {
        let cases = [
            ("5", integer(5)),
            ("10", integer(10)),
            ("-5", integer(-5)),
            ("-10", integer(-10)),
        ];
        for (input, expected) in cases {
            assert_eq!(eval_input(input), expected, "input: {input}");
        }
    }

    #[test]
    fn boolean_expressions() {
        let cases = [("true", boolean(true)), ("false", boolean(false))];
        for (input, expected) in cases {
            assert_eq!(eval_input(input), expected, "input: {input}");
        }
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
}
