use std::fmt;

use crate::token::Token;

#[derive(Debug, PartialEq)]
pub enum ParseError {
    ExpectedToken { expected: Token, found: Token },
    ExpectedIdentifier { found: Token },
    ExpectedExpression { found: Token },
    ExpectedCommaOrClose { close: Token, found: Token },
    IntegerTooLarge(String),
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
            ParseError::ExpectedCommaOrClose { close, found } => {
                write!(
                    f,
                    "expected `,` or {}, found {}",
                    describe(close),
                    describe(found)
                )
            }
            ParseError::IntegerTooLarge(literal) => write!(f, "integer `{literal}` too large"),
            ParseError::UnterminatedString(text) => write!(f, "unterminated string `\"{text}`"),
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
