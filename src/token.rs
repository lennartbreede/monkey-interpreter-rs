use std::fmt;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Token {
    Illegal(char),
    UnterminatedString(String),
    Eof,

    Ident(String),
    Int(String),
    Str(String),

    // Operators
    Assign,
    Plus,
    Minus,
    Bang,
    Asterisk,
    Slash,

    Lt,
    Gt,

    Eq,
    NotEq,

    // Delimiters
    Comma,
    Semicolon,
    Colon,

    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,

    // Keywords
    Fn,
    Let,
    True,
    False,
    If,
    Else,
    Return,
    Macro,
}

impl Token {
    pub fn lookup(word: &str) -> Option<Token> {
        match word {
            "fn" => Some(Token::Fn),
            "let" => Some(Token::Let),
            "true" => Some(Token::True),
            "false" => Some(Token::False),
            "if" => Some(Token::If),
            "else" => Some(Token::Else),
            "return" => Some(Token::Return),
            "macro" => Some(Token::Macro),
            _ => None,
        }
    }
}

impl fmt::Display for Token {
    /// Writes the token as it appears in source code.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Token::Illegal(ch) => return write!(f, "{ch}"),
            Token::UnterminatedString(text) => return write!(f, "\"{text}"),
            Token::Eof => "EOF",

            Token::Ident(text) | Token::Int(text) => text.as_str(),
            Token::Str(text) => return write!(f, "\"{text}\""),

            Token::Assign => "=",
            Token::Plus => "+",
            Token::Minus => "-",
            Token::Bang => "!",
            Token::Asterisk => "*",
            Token::Slash => "/",

            Token::Lt => "<",
            Token::Gt => ">",

            Token::Eq => "==",
            Token::NotEq => "!=",

            Token::Comma => ",",
            Token::Semicolon => ";",
            Token::Colon => ":",

            Token::LParen => "(",
            Token::RParen => ")",
            Token::LBrace => "{",
            Token::RBrace => "}",
            Token::LBracket => "[",
            Token::RBracket => "]",

            Token::Fn => "fn",
            Token::Let => "let",
            Token::True => "true",
            Token::False => "false",
            Token::If => "if",
            Token::Else => "else",
            Token::Return => "return",
            Token::Macro => "macro",
        };
        f.write_str(text)
    }
}
