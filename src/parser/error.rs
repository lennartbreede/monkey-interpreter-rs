use std::fmt;

use crate::token::Token;

#[derive(Debug, PartialEq)]
pub enum ParseError {
    ExpectedToken { expected: Token, found: Token },
    ExpectedIdentifier { found: Token },
    ExpectedExpression { found: Token },
    ExpectedCommaOrRParen { found: Token },
    IntegerTooLarge { literal: String },
    UnterminatedString(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::ExpectedToken { expected, found } => {
                write!(f, "expected `{expected}`, found {}", describe(found))
            }
            ParseError::ExpectedIdentifier { found } => {
                write!(f, "expected identifier, found {}", describe(found))
            }
            ParseError::ExpectedExpression { found } => {
                write!(f, "expected expression, found {}", describe(found))
            }
            ParseError::ExpectedCommaOrRParen { found } => {
                write!(f, "expected `,` or `)`, found {}", describe(found))
            }
            ParseError::IntegerTooLarge { literal } => write!(f, "integer `{literal}` too large"),
            ParseError::UnterminatedString(s) => write!(f, "unterminated string \"{s}"),
        }
    }
}

impl std::error::Error for ParseError {}

fn describe(token: &Token) -> String {
    match token {
        Token::Eof => "end of file".to_string(),
        _ => format!("`{token}`"),
    }
}
