use std::fmt;
use std::mem;

use crate::ast::{BlockStatement, Expression, InfixOperator, PrefixOperator, Program, Statement};
use crate::lexer::Lexer;
use crate::token::Token;

#[derive(Debug)]
pub enum ParseError {
    ExpectedToken { expected: Token, found: Token },
    ExpectedIdentifier { found: Token },
    ExpectedExpression { found: Token },
    ExpectedCommaOrRParen { found: Token },
    IntegerTooLarge { literal: String },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::ExpectedToken { expected, found } => write!(
                f,
                "expected next token to be `{expected}`, got `{found}` instead"
            ),
            ParseError::ExpectedIdentifier { found } => {
                write!(f, "expected next token to be IDENT, got `{found}` instead")
            }
            ParseError::ExpectedExpression { found } => {
                write!(f, "expected expression, got `{found}` instead")
            }
            ParseError::ExpectedCommaOrRParen { found } => {
                write!(f, "expected `,` or `)`, got `{found}` instead")
            }
            ParseError::IntegerTooLarge { literal } => write!(f, "integer `{literal}` too large"),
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
    Call,        // f(x)
}

impl Precedence {
    fn of(token: &Token) -> Self {
        match token {
            Token::Eq | Token::NotEq => Self::Equals,
            Token::Lt | Token::Gt => Self::LessGreater,
            Token::Plus | Token::Minus => Self::Sum,
            Token::Asterisk | Token::Slash => Self::Product,
            Token::LParen => Self::Call,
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
        match &self.curr {
            Token::Let => self.parse_let_statement(),
            Token::Return => self.parse_return_statement(),
            _ => self.parse_expression_statement(),
        }
    }

    fn parse_let_statement(&mut self) -> Result<Statement, ParseError> {
        debug_assert_eq!(self.curr, Token::Let);
        self.advance();
        let name = self.expect_ident()?;
        self.expect(Token::Assign)?;
        let value = self.parse_expression(Precedence::Lowest)?;
        self.skip(Token::Semicolon);
        Ok(Statement::Let { name, value })
    }

    fn parse_return_statement(&mut self) -> Result<Statement, ParseError> {
        debug_assert_eq!(self.curr, Token::Return);
        self.advance();
        let value = self.parse_expression(Precedence::Lowest)?;
        self.skip(Token::Semicolon);
        Ok(Statement::Return(value))
    }

    fn parse_expression_statement(&mut self) -> Result<Statement, ParseError> {
        let value = self.parse_expression(Precedence::Lowest)?;
        self.skip(Token::Semicolon);
        Ok(Statement::Expression(value))
    }

    fn parse_expression(&mut self, precedence: Precedence) -> Result<Expression, ParseError> {
        let mut left = self.parse_prefix()?;
        while precedence < Precedence::of(&self.curr) {
            left = self.parse_infix(left)?;
        }
        Ok(left)
    }

    fn parse_prefix(&mut self) -> Result<Expression, ParseError> {
        match self.curr {
            Token::Int(_) => self.parse_integer(),
            Token::Ident(_) => self.parse_identifier(),
            Token::True | Token::False => self.parse_boolean(),
            Token::Bang | Token::Minus => self.parse_prefix_expression(),
            Token::LParen => self.parse_grouped_expression(),
            Token::If => self.parse_if_expression(),
            Token::Function => self.parse_function_expression(),
            _ => Err(ParseError::ExpectedExpression {
                found: self.curr.clone(),
            }),
        }
    }

    fn parse_infix(&mut self, left: Expression) -> Result<Expression, ParseError> {
        match self.curr {
            Token::LParen => self.parse_call_expression(left),
            _ => self.parse_infix_expression(left),
        }
    }

    fn parse_integer(&mut self) -> Result<Expression, ParseError> {
        let value = self.expect_int()?;
        Ok(Expression::Integer(value))
    }

    fn parse_identifier(&mut self) -> Result<Expression, ParseError> {
        let name = self.expect_ident()?;
        Ok(Expression::Identifier(name))
    }

    fn parse_boolean(&mut self) -> Result<Expression, ParseError> {
        let expr = Expression::Boolean(self.curr == Token::True);
        self.advance();
        Ok(expr)
    }

    fn parse_prefix_expression(&mut self) -> Result<Expression, ParseError> {
        let operator = match self.curr {
            Token::Minus => PrefixOperator::Neg,
            Token::Bang => PrefixOperator::Not,
            _ => unreachable!("parse_prefix only dispatches `-` and `!` here"),
        };
        self.advance();
        let right = self.parse_expression(Precedence::Prefix)?;
        Ok(Expression::Prefix {
            operator,
            right: Box::new(right),
        })
    }

    fn parse_grouped_expression(&mut self) -> Result<Expression, ParseError> {
        self.expect(Token::LParen)?;
        let expr = self.parse_expression(Precedence::Lowest)?;
        self.expect(Token::RParen)?;
        Ok(expr)
    }

    fn parse_if_expression(&mut self) -> Result<Expression, ParseError> {
        debug_assert_eq!(self.curr, Token::If);
        self.advance();
        let condition = Box::new(self.parse_grouped_expression()?);
        let consequence = self.parse_block()?;
        let alternative = if self.curr == Token::Else {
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

    fn parse_function_expression(&mut self) -> Result<Expression, ParseError> {
        debug_assert_eq!(self.curr, Token::Function);
        self.advance();
        let parameters = self.parse_parameters()?;
        let body = self.parse_block()?;
        Ok(Expression::Function { parameters, body })
    }

    fn parse_parameters(&mut self) -> Result<Vec<String>, ParseError> {
        self.expect(Token::LParen)?;
        let mut parameters = Vec::new();
        if self.curr != Token::RParen {
            loop {
                parameters.push(self.expect_ident()?);
                match self.curr {
                    Token::Comma => self.advance(),
                    Token::RParen => break,
                    _ => {
                        return Err(ParseError::ExpectedCommaOrRParen {
                            found: self.curr.clone(),
                        });
                    }
                }
            }
        }
        self.expect(Token::RParen)?;
        Ok(parameters)
    }

    fn parse_block(&mut self) -> Result<BlockStatement, ParseError> {
        self.expect(Token::LBrace)?;
        let mut statements = Vec::new();
        while self.curr != Token::RBrace && self.curr != Token::Eof {
            let statement = self.parse_statement()?;
            statements.push(statement);
        }
        self.expect(Token::RBrace)?;
        Ok(BlockStatement { statements })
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
            _ => unreachable!(
                "`{}` has a precedence in Precedence::of but no InfixOperator mapping",
                self.curr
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

    fn parse_call_expression(&mut self, left: Expression) -> Result<Expression, ParseError> {
        debug_assert_eq!(self.curr, Token::LParen);
        self.advance();
        let mut arguments = Vec::new();
        if self.curr != Token::RParen {
            loop {
                arguments.push(self.parse_expression(Precedence::Lowest)?);
                match self.curr {
                    Token::Comma => self.advance(),
                    Token::RParen => break,
                    _ => {
                        return Err(ParseError::ExpectedCommaOrRParen {
                            found: self.curr.clone(),
                        });
                    }
                }
            }
        }
        self.expect(Token::RParen)?;
        Ok(Expression::Call {
            function: Box::new(left),
            arguments,
        })
    }

    fn advance(&mut self) {
        self.curr = mem::replace(&mut self.peek, self.lexer.next_token());
    }

    fn skip(&mut self, token: Token) {
        if self.curr == token {
            self.advance();
        }
    }

    fn expect(&mut self, token: Token) -> Result<(), ParseError> {
        if self.curr == token {
            self.advance();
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
                self.advance();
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
        self.advance();
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(input: &str) -> Program {
        let lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer);
        parser
            .parse_program()
            .expect("this program should parse without errors")
    }

    fn int(value: i64) -> Expression {
        Expression::Integer(value)
    }

    fn ident(name: &str) -> Expression {
        Expression::Identifier(name.to_string())
    }

    fn boolean(b: bool) -> Expression {
        Expression::Boolean(b)
    }

    fn prefix(operator: PrefixOperator, operand: Expression) -> Expression {
        Expression::Prefix {
            operator,
            right: Box::new(operand),
        }
    }

    fn infix(left: Expression, operator: InfixOperator, right: Expression) -> Expression {
        Expression::Infix {
            left: Box::new(left),
            operator,
            right: Box::new(right),
        }
    }

    fn function(parameters: Vec<String>, body: BlockStatement) -> Expression {
        Expression::Function { parameters, body }
    }

    fn block(statements: Vec<Statement>) -> BlockStatement {
        BlockStatement { statements }
    }

    fn empty_block() -> BlockStatement {
        block(Vec::new())
    }

    fn expr_stmt(value: Expression) -> Statement {
        Statement::Expression(value)
    }

    fn prefix_stmt(operator: PrefixOperator, operand: Expression) -> Statement {
        expr_stmt(prefix(operator, operand))
    }

    fn infix_stmt(left: Expression, operator: InfixOperator, right: Expression) -> Statement {
        expr_stmt(infix(left, operator, right))
    }

    fn if_stmt(alternative: Option<&str>) -> Statement {
        expr_stmt(Expression::If {
            condition: Box::new(infix(ident("x"), InfixOperator::Lt, ident("y"))),
            consequence: block(vec![expr_stmt(ident("x"))]),
            alternative: alternative.map(|s| block(vec![expr_stmt(ident(s))])),
        })
    }

    fn function_stmt(parameters: &[&str], body: BlockStatement) -> Statement {
        expr_stmt(function(
            parameters.iter().map(|s| s.to_string()).collect(),
            body,
        ))
    }

    #[test]
    fn let_statements() {
        let input = "let x = 5;
let y = 10;
let foobar = 838383;";
        let program = parse(input);
        let let_statement = |name: &str, value: i64| Statement::Let {
            name: name.to_string(),
            value: int(value),
        };
        let expected = [
            let_statement("x", 5),
            let_statement("y", 10),
            let_statement("foobar", 838383),
        ];
        assert_eq!(program.statements, expected)
    }

    #[test]
    fn return_statements() {
        let input = "return 5;
return 10;
return 993322;";
        let program = parse(input);
        let return_statement = |value: i64| Statement::Return(int(value));
        let expected = [
            return_statement(5),
            return_statement(10),
            return_statement(993322),
        ];
        assert_eq!(program.statements, expected)
    }

    #[test]
    fn identifier_expressions() {
        let input = "foobar;";
        let program = parse(input);
        let expected = [expr_stmt(ident("foobar"))];
        assert_eq!(program.statements, expected);
    }

    #[test]
    fn integer_literal_expressions() {
        let input = "5;";
        let program = parse(input);
        let expected = [expr_stmt(int(5))];
        assert_eq!(program.statements, expected);
    }

    #[test]
    fn boolean_expressions() {
        let input = "true;
false;";
        let program = parse(input);
        let expected = [expr_stmt(boolean(true)), expr_stmt(boolean(false))];
        assert_eq!(program.statements, expected);
    }

    #[test]
    fn if_expressions() {
        let input = "if (x < y) { x };
if (x < y) { x } else { y }";
        let program = parse(input);
        let expected = [if_stmt(None), if_stmt(Some("y"))];
        assert_eq!(program.statements, expected);
    }

    #[test]
    fn function_expressions() {
        let program = parse("fn(x, y) { x + y; }");
        let expected = [function_stmt(
            &["x", "y"],
            block(vec![infix_stmt(ident("x"), InfixOperator::Add, ident("y"))]),
        )];
        assert_eq!(program.statements, expected);
    }

    #[test]
    fn function_parameters() {
        let cases = [
            ("fn() {}", vec![function_stmt(&[], empty_block())]),
            ("fn(x) {}", vec![function_stmt(&["x"], empty_block())]),
            (
                "fn(x, y, z) {}",
                vec![function_stmt(&["x", "y", "z"], empty_block())],
            ),
        ];
        for (input, expected) in cases {
            let program = parse(input);
            assert_eq!(program.statements, expected);
        }
    }

    #[test]
    fn call_expressions() {
        let input = "add(1, 2 * 3, 4 + 5);";
        let program = parse(input);
        let expected = [expr_stmt(Expression::Call {
            function: Box::new(ident("add")),
            arguments: vec![
                int(1),
                infix(int(2), InfixOperator::Mul, int(3)),
                infix(int(4), InfixOperator::Add, int(5)),
            ],
        })];
        assert_eq!(program.statements, expected);
    }

    #[test]
    fn prefix_expressions() {
        let input = "!5;
-15;
!true;
!false;";
        let program = parse(input);
        let expected = [
            prefix_stmt(PrefixOperator::Not, int(5)),
            prefix_stmt(PrefixOperator::Neg, int(15)),
            prefix_stmt(PrefixOperator::Not, boolean(true)),
            prefix_stmt(PrefixOperator::Not, boolean(false)),
        ];
        assert_eq!(program.statements, expected);
    }

    #[test]
    fn infix_expressions() {
        let input = "5 + 5;
5 - 5;
5 * 5;
5 / 5;
5 > 5;
5 < 5;
5 == 5;
5 != 5;
true == true;
true != false;
false == false;";
        let program = parse(input);
        let expected = [
            infix_stmt(int(5), InfixOperator::Add, int(5)),
            infix_stmt(int(5), InfixOperator::Sub, int(5)),
            infix_stmt(int(5), InfixOperator::Mul, int(5)),
            infix_stmt(int(5), InfixOperator::Div, int(5)),
            infix_stmt(int(5), InfixOperator::Gt, int(5)),
            infix_stmt(int(5), InfixOperator::Lt, int(5)),
            infix_stmt(int(5), InfixOperator::Eq, int(5)),
            infix_stmt(int(5), InfixOperator::NotEq, int(5)),
            infix_stmt(boolean(true), InfixOperator::Eq, boolean(true)),
            infix_stmt(boolean(true), InfixOperator::NotEq, boolean(false)),
            infix_stmt(boolean(false), InfixOperator::Eq, boolean(false)),
        ];
        assert_eq!(program.statements, expected);
    }

    #[test]
    fn operator_precedence() {
        let cases = [
            ("-a * b", "((-a) * b)"),
            ("!-a", "(!(-a))"),
            ("a + b + c", "((a + b) + c)"),
            ("a + b - c", "((a + b) - c)"),
            ("a * b * c", "((a * b) * c)"),
            ("a * b / c", "((a * b) / c)"),
            ("a + b / c", "(a + (b / c))"),
            ("a + b * c + d / e - f", "(((a + (b * c)) + (d / e)) - f)"),
            ("3 + 4; -5 * 5", "(3 + 4)((-5) * 5)"),
            ("5 > 4 == 3 < 4", "((5 > 4) == (3 < 4))"),
            ("5 < 4 != 3 > 4", "((5 < 4) != (3 > 4))"),
            (
                "3 + 4 * 5 == 3 * 1 + 4 * 5",
                "((3 + (4 * 5)) == ((3 * 1) + (4 * 5)))",
            ),
            ("true", "true"),
            ("false", "false"),
            ("3 > 5 == false", "((3 > 5) == false)"),
            ("3 < 5 == true", "((3 < 5) == true)"),
            ("1 + (2 + 3) + 4", "((1 + (2 + 3)) + 4)"),
            ("(5 + 5) * 2", "((5 + 5) * 2)"),
            ("2 / (5 + 5)", "(2 / (5 + 5))"),
            ("-(5 + 5)", "(-(5 + 5))"),
            ("!(true == true)", "(!(true == true))"),
            ("a + add(b * c) + d", "((a + add((b * c))) + d)"),
            (
                "add(a, b, 1, 2 * 3, 4 + 5, add(6, 7 * 8))",
                "add(a, b, 1, (2 * 3), (4 + 5), add(6, (7 * 8)))",
            ),
            (
                "add(a + b + c * d / f + g)",
                "add((((a + b) + ((c * d) / f)) + g))",
            ),
        ];
        for (input, expected) in cases {
            let program = parse(input);
            assert_eq!(program.to_string(), expected, "input: {input}");
        }
    }
}
