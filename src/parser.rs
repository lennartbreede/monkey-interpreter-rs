use crate::ast::{Block, Expression, InfixOperator, PrefixOperator, Program, Statement};
use crate::lexer::Lexer;
use crate::token::Token;

mod error;
pub use error::ParseError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Precedence {
    Lowest,
    Equals,      // ==, !=
    LessGreater, // <, >
    Sum,         // +, -
    Product,     // *, /
    Prefix,      // -x, !x
    Call,        // f(x)
    Index,       // [x]
}

impl Precedence {
    fn of(token: &Token) -> Self {
        match token {
            Token::Eq | Token::NotEq => Self::Equals,
            Token::Lt | Token::Gt => Self::LessGreater,
            Token::Plus | Token::Minus => Self::Sum,
            Token::Asterisk | Token::Slash => Self::Product,
            Token::LParen => Self::Call,
            Token::LBracket => Self::Index,
            _ => Self::Lowest,
        }
    }
}

#[derive(Clone, Copy)]
enum Delimiter {
    Paren,
    Bracket,
    Brace,
}

impl Delimiter {
    fn pair(self) -> (Token, Token) {
        match self {
            Self::Paren => (Token::LParen, Token::RParen),
            Self::Bracket => (Token::LBracket, Token::RBracket),
            Self::Brace => (Token::LBrace, Token::RBrace),
        }
    }
}

#[derive(Debug)]
pub struct Parser {
    lexer: Lexer,
    current: Token,
}

impl Parser {
    pub fn new(mut lexer: Lexer) -> Self {
        let current = lexer.next_token();
        Self { lexer, current }
    }

    /// Parses the whole input into a [`Program`].
    ///
    /// # Errors
    ///
    /// Returns every [`ParseError`] found. After an error, parsing skips to
    /// the next `;` and continues, so one call reports all syntax errors.
    pub fn parse_program(&mut self) -> Result<Program, Vec<ParseError>> {
        let mut statements = Vec::new();
        let mut errors = Vec::new();
        while self.current != Token::Eof {
            match self.parse_statement() {
                Ok(statement) => statements.push(statement),
                Err(error) => {
                    errors.push(error);
                    while self.current != Token::Semicolon && self.current != Token::Eof {
                        self.advance();
                    }
                    self.advance();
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
        match self.current {
            Token::Let => self.parse_let(),
            Token::Return => self.parse_return(),
            _ => self.parse_expression_statement(),
        }
    }

    fn parse_let(&mut self) -> Result<Statement, ParseError> {
        self.expect(Token::Let)?;
        let name = self.expect_identifier()?;
        self.expect(Token::Assign)?;
        let value = self.parse_expression(Precedence::Lowest)?;
        self.skip(&Token::Semicolon);
        Ok(Statement::Let { name, value })
    }

    fn parse_return(&mut self) -> Result<Statement, ParseError> {
        self.expect(Token::Return)?;
        let value = self.parse_expression(Precedence::Lowest)?;
        self.skip(&Token::Semicolon);
        Ok(Statement::Return(value))
    }

    fn parse_expression_statement(&mut self) -> Result<Statement, ParseError> {
        let expression = self.parse_expression(Precedence::Lowest)?;
        self.skip(&Token::Semicolon);
        Ok(Statement::Expression(expression))
    }

    fn parse_expression(&mut self, precedence: Precedence) -> Result<Expression, ParseError> {
        let mut left = self.parse_prefix()?;
        while precedence < Precedence::of(&self.current) {
            left = self.parse_infix(left)?;
        }
        Ok(left)
    }

    fn parse_prefix(&mut self) -> Result<Expression, ParseError> {
        match &self.current {
            Token::Int(_) => self.parse_integer(),
            Token::Ident(_) => self.parse_identifier(),
            Token::True | Token::False => Ok(self.parse_boolean()),
            Token::Str(_) => Ok(self.parse_string()),
            Token::LBracket => self.parse_array(),
            Token::LBrace => self.parse_hash(),
            Token::Bang | Token::Minus => self.parse_prefix_operator(),
            Token::LParen => self.parse_grouped(),
            Token::If => self.parse_if(),
            Token::Fn => self.parse_function(),
            Token::Macro => self.parse_macro(),
            Token::UnterminatedString(text) => Err(ParseError::UnterminatedString(text.clone())),
            _ => Err(ParseError::ExpectedExpression {
                found: self.current.clone(),
            }),
        }
    }

    fn parse_integer(&mut self) -> Result<Expression, ParseError> {
        let Token::Int(literal) = &self.current else {
            unreachable!("parse_prefix only dispatches Int here")
        };
        let number = literal
            .parse()
            .map_err(|_| ParseError::IntegerTooLarge(literal.clone()))?;
        self.advance();
        Ok(Expression::Integer(number))
    }

    fn parse_identifier(&mut self) -> Result<Expression, ParseError> {
        let name = self.expect_identifier()?;
        Ok(Expression::Identifier(name))
    }

    fn parse_boolean(&mut self) -> Expression {
        let expression = Expression::Boolean(self.current == Token::True);
        self.advance();
        expression
    }

    fn parse_string(&mut self) -> Expression {
        let Token::Str(text) = &self.current else {
            unreachable!("parse_prefix only dispatches Str here")
        };
        let text = text.clone();
        self.advance();
        Expression::Str(text)
    }

    fn parse_array(&mut self) -> Result<Expression, ParseError> {
        let array = self.parse_list(Delimiter::Bracket, |parser| {
            parser.parse_expression(Precedence::Lowest)
        })?;
        Ok(Expression::Array(array))
    }

    fn parse_hash(&mut self) -> Result<Expression, ParseError> {
        let pairs = self.parse_list(Delimiter::Brace, |parser| {
            let key = parser.parse_expression(Precedence::Lowest)?;
            parser.expect(Token::Colon)?;
            let value = parser.parse_expression(Precedence::Lowest)?;
            Ok((key, value))
        })?;
        Ok(Expression::Hash(pairs))
    }

    fn parse_prefix_operator(&mut self) -> Result<Expression, ParseError> {
        let operator = match self.current {
            Token::Minus => PrefixOperator::Neg,
            Token::Bang => PrefixOperator::Not,
            _ => unreachable!("parse_prefix only dispatches `-` and `!` here"),
        };
        self.advance();
        let operand = self.parse_expression(Precedence::Prefix)?;
        Ok(Expression::Prefix {
            operator,
            operand: Box::new(operand),
        })
    }

    fn parse_grouped(&mut self) -> Result<Expression, ParseError> {
        self.expect(Token::LParen)?;
        let expression = self.parse_expression(Precedence::Lowest)?;
        self.expect(Token::RParen)?;
        Ok(expression)
    }

    fn parse_if(&mut self) -> Result<Expression, ParseError> {
        self.expect(Token::If)?;
        let condition = Box::new(self.parse_grouped()?);
        let consequence = self.parse_block()?;
        let alternative = if self.current == Token::Else {
            self.advance();
            Some(self.parse_block()?)
        } else {
            None
        };

        Ok(Expression::If {
            condition,
            consequence,
            alternative,
        })
    }

    fn parse_function(&mut self) -> Result<Expression, ParseError> {
        self.expect(Token::Fn)?;
        let parameters = self.parse_list(Delimiter::Paren, Self::expect_identifier)?;
        let body = self.parse_block()?;
        Ok(Expression::Function { parameters, body })
    }

    fn parse_macro(&mut self) -> Result<Expression, ParseError> {
        self.expect(Token::Macro)?;
        let parameters = self.parse_list(Delimiter::Paren, Self::expect_identifier)?;
        let body = self.parse_block()?;
        Ok(Expression::Macro { parameters, body })
    }

    fn parse_infix(&mut self, left: Expression) -> Result<Expression, ParseError> {
        match self.current {
            Token::LBracket => self.parse_index(left),
            Token::LParen => self.parse_call(left),
            _ => self.parse_infix_operator(left),
        }
    }

    fn parse_index(&mut self, left: Expression) -> Result<Expression, ParseError> {
        self.expect(Token::LBracket)?;
        let index = self.parse_expression(Precedence::Lowest)?;
        self.expect(Token::RBracket)?;
        Ok(Expression::Index {
            left: Box::new(left),
            index: Box::new(index),
        })
    }

    fn parse_call(&mut self, left: Expression) -> Result<Expression, ParseError> {
        let arguments = self.parse_list(Delimiter::Paren, |parser| {
            parser.parse_expression(Precedence::Lowest)
        })?;
        Ok(Expression::Call {
            function: Box::new(left),
            arguments,
        })
    }

    fn parse_infix_operator(&mut self, left: Expression) -> Result<Expression, ParseError> {
        let precedence = Precedence::of(&self.current);
        let operator = match self.current {
            Token::Plus => InfixOperator::Add,
            Token::Minus => InfixOperator::Sub,
            Token::Asterisk => InfixOperator::Mul,
            Token::Slash => InfixOperator::Div,
            Token::Gt => InfixOperator::Gt,
            Token::Lt => InfixOperator::Lt,
            Token::Eq => InfixOperator::Eq,
            Token::NotEq => InfixOperator::NotEq,
            _ => unreachable!(
                "`{}` has a precedence in Precedence::of but no InfixOperator mapping",
                self.current
            ),
        };
        self.advance();
        let right = self.parse_expression(precedence)?;
        Ok(Expression::Infix {
            left: Box::new(left),
            operator,
            right: Box::new(right),
        })
    }

    fn parse_block(&mut self) -> Result<Block, ParseError> {
        self.expect(Token::LBrace)?;
        let mut statements = Vec::new();
        while self.current != Token::RBrace && self.current != Token::Eof {
            let statement = self.parse_statement()?;
            statements.push(statement);
        }
        self.expect(Token::RBrace)?;
        Ok(Block { statements })
    }

    fn parse_list<T>(
        &mut self,
        delimiter: Delimiter,
        parse_item: impl Fn(&mut Self) -> Result<T, ParseError>,
    ) -> Result<Vec<T>, ParseError> {
        let (open, close) = delimiter.pair();
        self.expect(open)?;
        let mut list = Vec::new();
        if self.current != close {
            loop {
                list.push(parse_item(self)?);
                match &self.current {
                    Token::Comma => self.advance(),
                    _ if self.current == close => break,
                    _ => {
                        return Err(ParseError::ExpectedCommaOrClose {
                            close,
                            found: self.current.clone(),
                        });
                    }
                }
            }
        }
        self.expect(close)?;
        Ok(list)
    }

    fn advance(&mut self) {
        self.current = self.lexer.next_token();
    }

    fn skip(&mut self, token: &Token) {
        if &self.current == token {
            self.advance();
        }
    }

    fn expect(&mut self, token: Token) -> Result<(), ParseError> {
        if self.current == token {
            self.advance();
            Ok(())
        } else {
            Err(ParseError::ExpectedToken {
                expected: token,
                found: self.current.clone(),
            })
        }
    }

    fn expect_identifier(&mut self) -> Result<String, ParseError> {
        match &self.current {
            Token::Ident(name) => {
                let name = name.clone();
                self.advance();
                Ok(name)
            }
            _ => Err(ParseError::ExpectedIdentifier {
                found: self.current.clone(),
            }),
        }
    }
}

#[cfg(test)]
mod tests;
