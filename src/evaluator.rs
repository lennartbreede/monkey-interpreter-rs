use crate::ast::{Block, Expression, InfixOperator, PrefixOperator, Program, Statement};
use crate::object::Object;

#[derive(Debug)]
pub enum EvalError {}

#[derive(Debug)]
enum Unwind {
    Return(Object),
    #[expect(dead_code, reason = "constructed once EvalError gets variants in 3.8")]
    Error(EvalError),
}

type Result<T> = std::result::Result<T, Unwind>;

pub fn eval(program: &Program) -> std::result::Result<Object, EvalError> {
    let mut result = Object::Null;
    for statement in &program.statements {
        result = match eval_statement(statement) {
            Ok(object) => object,
            Err(Unwind::Return(object)) => return Ok(object),
            Err(Unwind::Error(eval_error)) => return Err(eval_error),
        };
    }
    Ok(result)
}

fn eval_block(block: &Block) -> Result<Object> {
    let mut result = Object::Null;
    for statement in &block.statements {
        result = eval_statement(statement)?;
    }
    Ok(result)
}

fn eval_statement(statement: &Statement) -> Result<Object> {
    match statement {
        Statement::Let { name: _, value: _ } => todo!(),
        Statement::Return(value) => {
            let value = eval_expression(value)?;
            Err(Unwind::Return(value))
        }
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
            left,
            operator,
            right,
        } => {
            let left = eval_expression(left)?;
            let right = eval_expression(right)?;
            Ok(apply_infix(*operator, left, right))
        }
        Expression::If {
            condition,
            consequence,
            alternative,
        } => {
            let condition = eval_expression(condition)?;
            if condition.is_truthy() {
                eval_block(consequence)
            } else if let Some(alternative) = alternative {
                eval_block(alternative)
            } else {
                Ok(Object::Null)
            }
        }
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
    Object::Boolean(!operand.is_truthy())
}

fn apply_neg(operand: Object) -> Object {
    match operand {
        Object::Integer(number) => Object::Integer(-number),
        _ => Object::Null,
    }
}

fn apply_infix(operator: InfixOperator, left: Object, right: Object) -> Object {
    match (operator, left, right) {
        (operator, Object::Integer(left), Object::Integer(right)) => {
            apply_integer_infix(operator, left, right)
        }
        (InfixOperator::Eq, left, right) => Object::Boolean(left == right),
        (InfixOperator::NotEq, left, right) => Object::Boolean(left != right),
        _ => Object::Null,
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

    fn null() -> Object {
        Object::Null
    }

    #[test]
    fn integer_expressions() {
        let cases = [
            ("5", integer(5)),
            ("10", integer(10)),
            ("-5", integer(-5)),
            ("-10", integer(-10)),
            ("5 + 5 + 5 + 5 - 10", integer(10)),
            ("2 * 2 * 2 * 2 * 2", integer(32)),
            ("-50 + 100 + -50", integer(0)),
            ("5 * 2 + 10", integer(20)),
            ("5 + 2 * 10", integer(25)),
            ("20 + 2 * -10", integer(0)),
            ("50 / 2 * 2 + 10", integer(60)),
            ("2 * (5 + 10)", integer(30)),
            ("3 * 3 * 3 + 10", integer(37)),
            ("3 * (3 * 3) + 10", integer(37)),
            ("(5 + 10 * 2 + 15 / 3) * 2 + -10", integer(50)),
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
        ];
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

    #[test]
    fn if_else_expressions() {
        let cases = [
            ("if (true) { 10 }", integer(10)),
            ("if (false) { 10 }", null()),
            ("if (1) { 10 }", integer(10)),
            ("if (1 < 2) { 10 }", integer(10)),
            ("if (1 > 2) { 10 }", null()),
            ("if (1 > 2) { 10 } else { 20 }", integer(20)),
            ("if (1 < 2) { 10 } else { 20 }", integer(10)),
        ];
        for (input, expected) in cases {
            assert_eq!(eval_input(input), expected, "input: {input}");
        }
    }

    #[test]
    fn return_statements() {
        let cases = [
            ("return 10;", integer(10)),
            ("return 10; 9;", integer(10)),
            ("return 2 * 5; 9;", integer(10)),
            ("9; return 2 * 5; 9;", integer(10)),
            (
                "if (10 > 1) {
  if (10 > 1) {
    return 10;
  }
  return 1;
}",
                integer(10),
            ),
        ];
        for (input, expected) in cases {
            assert_eq!(eval_input(input), expected, "input: {input}");
        }
    }
}
