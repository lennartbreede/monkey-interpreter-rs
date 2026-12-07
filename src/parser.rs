use std::mem;

use crate::ast::{Expression, Program, Statement};
use crate::lexer::Lexer;
use crate::token::Token;

#[derive(Debug)]
pub enum ParseError {
    UnexpectedToken { expected: Token, got: Token },
    ExpectedIdent { got: Token },
    ExpectedInt { got: Token },
    IntegerParsing(String),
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
        let value = self.parse_expression()?;
        self.skip(Token::Semicolon);
        Ok(Statement::Let { name, value })
    }

    fn parse_return_statement(&mut self) -> Result<Statement, ParseError> {
        self.expect(Token::Return)?;
        let value = self.parse_expression()?;
        self.skip(Token::Semicolon);
        Ok(Statement::Return { value })
    }

    fn parse_expression_statement(&mut self) -> Result<Statement, ParseError> {
        let value = self.parse_expression()?;
        self.skip(Token::Semicolon);
        Ok(Statement::Expression { value })
    }

    fn parse_expression(&mut self) -> Result<Expression, ParseError> {
        // WARNING: Currently we assume integer literals
        self.parse_integer()
    }

    fn parse_integer(&mut self) -> Result<Expression, ParseError> {
        let Token::Int(ref number) = self.curr else {
            return Err(ParseError::ExpectedInt {
                got: self.curr.clone(),
            });
        };
        match number.parse::<i64>() {
            Ok(value) => {
                self.next_token();
                Ok(Expression::Integer { value })
            }
            Err(_) => Err(ParseError::IntegerParsing(number.clone())),
        }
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
            Err(ParseError::UnexpectedToken {
                expected: token,
                got: self.curr.clone(),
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
            _ => Err(ParseError::ExpectedIdent {
                got: self.curr.clone(),
            }),
        }
    }

    fn next_token(&mut self) {
        self.curr = mem::replace(&mut self.peek, self.lexer.next_token());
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
