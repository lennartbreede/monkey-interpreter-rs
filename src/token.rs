#[derive(Debug, PartialEq, Eq)]
pub enum Token {
    Illegal(char),
    Eof,

    Ident(String),
    Int(String),

    // Operators
    Assign,
    Plus,

    // Delimiters
    Comma,
    Semicolon,

    LParen,
    RParen,
    LBrace,
    RBrace,

    // Keywords
    Function,
    Let,
}
