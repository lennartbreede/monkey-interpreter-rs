use std::fmt;
use std::mem;

use crate::ast::{Expression, InfixOperator, PrefixOperator, Program, Statement};
use crate::lexer::Lexer;
use crate::token::Token;

#[derive(Debug)]
pub enum ParseError {
    ExpectedToken { expected: Token, found: Token },
    ExpectedIdentifier { found: Token },
    ExpectedExpression { found: Token },
    IntegerTooLarge { literal: String },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::ExpectedToken { expected, found } => write!(
                f,
                "expected next token to be {expected}, got {found} instead"
            ),
            ParseError::ExpectedIdentifier { found } => {
                write!(f, "expected next token to be IDENT, got {found} instead")
            }
            ParseError::ExpectedExpression { found } => {
                write!(f, "expected expression, got {found} instead")
            }
            ParseError::IntegerTooLarge { literal } => write!(f, "integer {literal} too large"),
        }
    }
}

impl std::error::Error for ParseError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Precedence {
    Lowest,
    Equals,      // ==, !=
    LessGreater, // <, >
    Sum,         // +, -
    Product,     // *, /
    Prefix,      // -x, !x
    _Call,       // f(x)
}

impl Precedence {
    fn of(token: &Token) -> Self {
        match token {
            Token::Eq | Token::NotEq => Self::Equals,
            Token::Lt | Token::Gt => Self::LessGreater,
            Token::Plus | Token::Minus => Self::Sum,
            Token::Asterisk | Token::Slash => Self::Product,
            _ => Self::Lowest,
        }
    }
}

#[derive(Debug)]
pub struct Parser {
    lexer: Lexer,
    curr: Token,
    peek: Token,
}

impl Parser {
    pub fn new(mut lexer: Lexer) -> Self {
        let curr = lexer.next_token();
        let peek = lexer.next_token();
        Self { lexer, curr, peek }
    }

    pub fn parse_program(&mut self) -> Result<Program, Vec<ParseError>> {
        let mut statements = Vec::new();
        let mut errors = Vec::new();

        while self.curr != Token::Eof {
            match self.parse_statement() {
                Ok(statement) => statements.push(statement),
                Err(error) => {
                    errors.push(error);
                    while self.curr != Token::Semicolon && self.curr != Token::Eof {
                        self.next_token();
                    }
                    self.next_token();
                }
            }
        }

        if errors.is_empty() {
            Ok(Program { statements })
        } else {
            Err(errors)
        }
    }

    fn parse_statement(&mut self) -> Result<Statement, ParseError> {
        match self.curr {
            Token::Let => self.parse_let_statement(),
            Token::Return => self.parse_return_statement(),
            _ => self.parse_expression_statement(),
        }
    }

    fn parse_let_statement(&mut self) -> Result<Statement, ParseError> {
        self.expect(Token::Let)?;
        let name = self.expect_ident()?;
        self.expect(Token::Assign)?;
        let value = self.parse_expression(Precedence::Lowest)?;
        self.skip(Token::Semicolon);
        Ok(Statement::Let { name, value })
    }

    fn parse_return_statement(&mut self) -> Result<Statement, ParseError> {
        self.expect(Token::Return)?;
        let value = self.parse_expression(Precedence::Lowest)?;
        self.skip(Token::Semicolon);
        Ok(Statement::Return { value })
    }

    fn parse_expression_statement(&mut self) -> Result<Statement, ParseError> {
        let value = self.parse_expression(Precedence::Lowest)?;
        self.skip(Token::Semicolon);
        Ok(Statement::Expression { value })
    }

    fn parse_expression(&mut self, precedence: Precedence) -> Result<Expression, ParseError> {
        let mut left = self.parse_prefix()?;
        while precedence < Precedence::of(&self.curr) {
            left = self.parse_infix(left)?;
        }
        Ok(left)
    }

    fn parse_prefix(&mut self) -> Result<Expression, ParseError> {
        match &self.curr {
            Token::Int(_) => self.parse_integer(),
            Token::Ident(_) => self.parse_identifier(),
            Token::Bang | Token::Minus => self.parse_prefix_expression(),
            _ => Err(ParseError::ExpectedExpression {
                found: self.curr.clone(),
            }),
        }
    }

    fn parse_infix(&mut self, left: Expression) -> Result<Expression, ParseError> {
        self.parse_infix_expression(left)
    }

    fn parse_integer(&mut self) -> Result<Expression, ParseError> {
        let value = self.expect_int()?;
        Ok(Expression::Integer { value })
    }

    fn parse_identifier(&mut self) -> Result<Expression, ParseError> {
        let name = self.expect_ident()?;
        Ok(Expression::Identifier { name })
    }

    fn parse_prefix_expression(&mut self) -> Result<Expression, ParseError> {
        let operator = match self.curr {
            Token::Minus => PrefixOperator::Minus,
            Token::Bang => PrefixOperator::Bang,
            _ => unreachable!(),
        };
        self.next_token();
        let right = self.parse_expression(Precedence::Prefix)?;
        Ok(Expression::Prefix {
            operator,
            right: Box::new(right),
        })
    }

    fn parse_infix_expression(&mut self, left: Expression) -> Result<Expression, ParseError> {
        let precedence = Precedence::of(&self.curr);
        let operator = match self.curr {
            Token::Plus => InfixOperator::Add,
            Token::Minus => InfixOperator::Sub,
            Token::Asterisk => InfixOperator::Mul,
            Token::Slash => InfixOperator::Div,
            Token::Gt => InfixOperator::Gt,
            Token::Lt => InfixOperator::Lt,
            Token::Eq => InfixOperator::Eq,
            Token::NotEq => InfixOperator::NotEq,
            _ => unreachable!(),
        };
        self.next_token();
        let right = self.parse_expression(precedence)?;
        Ok(Expression::Infix {
            left: Box::new(left),
            operator,
            right: Box::new(right),
        })
    }

    fn next_token(&mut self) {
        self.curr = mem::replace(&mut self.peek, self.lexer.next_token());
    }

    fn skip(&mut self, token: Token) {
        if self.curr == token {
            self.next_token();
        }
    }

    fn expect(&mut self, token: Token) -> Result<(), ParseError> {
        if self.curr == token {
            self.next_token();
            Ok(())
        } else {
            Err(ParseError::ExpectedToken {
                expected: token,
                found: self.curr.clone(),
            })
        }
    }

    fn expect_ident(&mut self) -> Result<String, ParseError> {
        match self.curr {
            Token::Ident(ref name) => {
                let name = name.clone();
                self.next_token();
                Ok(name)
            }
            _ => Err(ParseError::ExpectedIdentifier {
                found: self.curr.clone(),
            }),
        }
    }

    fn expect_int(&mut self) -> Result<i64, ParseError> {
        let Token::Int(number) = &self.curr else {
            unreachable!("parse_prefix only dispatches Int here")
        };
        let value = number.parse().map_err(|_| ParseError::IntegerTooLarge {
            literal: number.clone(),
        })?;
        self.next_token();
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn let_statements() {
        let input = "let x = 5;
let y = 10;
let foobar = 838383;";

        let lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer);

        let program = parser
            .parse_program()
            .expect("this program should parse without errors");
        assert_eq!(program.statements.len(), 3);

        let expected = [("x", 5), ("y", 10), ("foobar", 838383)];
        for (statement, (expected_name, expected_value)) in program.statements.iter().zip(expected)
        {
            assert!(test_let_statement(statement, expected_name, expected_value))
        }
    }

    #[test]
    fn return_statements() {
        let input = "return 5;
return 10;
return 993322;";

        let lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer);

        let program = parser
            .parse_program()
            .expect("this program should parse without errors");
        assert_eq!(program.statements.len(), 3);

        let expected = [5, 10, 993322];
        for (statement, expected_value) in program.statements.iter().zip(expected) {
            assert!(test_return_statement(statement, expected_value))
        }
    }

    fn test_let_statement(statement: &Statement, expected_name: &str, expected_value: i64) -> bool {
        let Statement::Let { name, value } = statement else {
            return false;
        };
        if name != expected_name {
            return false;
        }
        match value {
            Expression::Integer { value } => value == &expected_value,
            _ => false,
        }
    }

    fn test_return_statement(statement: &Statement, expected_value: i64) -> bool {
        let Statement::Return { value } = statement else {
            return false;
        };
        match value {
            Expression::Integer { value } => value == &expected_value,
            _ => false,
        }
    }
}
