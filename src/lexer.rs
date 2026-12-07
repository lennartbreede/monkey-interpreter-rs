use crate::token::{Token, lookup_ident};

pub struct Lexer {
    input: Vec<char>,
    position: usize,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Self {
            input: input.chars().collect(),
            position: 0,
        }
    }

    fn current(&self) -> Option<char> {
        self.input.get(self.position).copied()
    }

    fn peek(&self) -> Option<char> {
        self.input.get(self.position + 1).copied()
    }

    fn advance(&mut self) {
        self.position += 1;
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace();

        let Some(ch) = self.current() else {
            return Token::Eof;
        };

        let token = match ch {
            '=' => {
                if self.peek() == Some('=') {
                    self.advance();
                    Token::Eq
                } else {
                    Token::Assign
                }
            }
            '+' => Token::Plus,
            '-' => Token::Minus,
            '!' => {
                if self.peek() == Some('=') {
                    self.advance();
                    Token::NotEq
                } else {
                    Token::Bang
                }
            }
            '/' => Token::Slash,
            '*' => Token::Asterisk,
            '<' => Token::Lt,
            '>' => Token::Gt,
            ';' => Token::Semicolon,
            ',' => Token::Comma,
            '(' => Token::LParen,
            ')' => Token::RParen,
            '{' => Token::LBrace,
            '}' => Token::RBrace,
            c if is_letter(c) => {
                let literal = self.read_identifier();
                return lookup_ident(&literal);
            }
            c if c.is_ascii_digit() => {
                let number = self.read_number();
                return Token::Int(number);
            }
            _ => Token::Illegal(ch),
        };

        self.advance();
        token
    }

    fn read_identifier(&mut self) -> String {
        let start = self.position;
        while self.current().is_some_and(is_letter) {
            self.advance();
        }
        self.input[start..self.position].iter().collect()
    }

    fn skip_whitespace(&mut self) {
        while self.current().is_some_and(|c| c.is_ascii_whitespace()) {
            self.advance();
        }
    }

    fn read_number(&mut self) -> String {
        let start = self.position;
        while self.current().is_some_and(|c| c.is_ascii_digit()) {
            self.advance();
        }
        self.input[start..self.position].iter().collect()
    }
}

impl Iterator for Lexer {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        match self.next_token() {
            Token::Eof => None,
            tok => Some(tok),
        }
    }
}

fn is_letter(c: char) -> bool {
    matches!(c, 'A'..='Z' | 'a'..='z' | '_')
}

#[cfg(test)]
mod tests {
    use super::Token::*;
    use super::*;

    #[test]
    fn next_token() {
        let input = "let five = 5;
let ten = 10;

let add = fn(x, y) {
  x + y;
};

let result = add(five, ten);
!-/*5;
5 < 10 > 5;

if (5 < 10) {
    return true;
} else {
    return false;
}

10 == 10;
10 != 9;
";

        let ident = |s: &str| Ident(s.to_string());
        let int = |s: &str| Int(s.to_string());

        let tests = [
            Let,
            ident("five"),
            Assign,
            int("5"),
            Semicolon,
            Let,
            ident("ten"),
            Assign,
            int("10"),
            Semicolon,
            Let,
            ident("add"),
            Assign,
            Function,
            LParen,
            ident("x"),
            Comma,
            ident("y"),
            RParen,
            LBrace,
            ident("x"),
            Plus,
            ident("y"),
            Semicolon,
            RBrace,
            Semicolon,
            Let,
            ident("result"),
            Assign,
            ident("add"),
            LParen,
            ident("five"),
            Comma,
            ident("ten"),
            RParen,
            Semicolon,
            Bang,
            Minus,
            Slash,
            Asterisk,
            int("5"),
            Semicolon,
            int("5"),
            Lt,
            int("10"),
            Gt,
            int("5"),
            Semicolon,
            If,
            LParen,
            int("5"),
            Lt,
            int("10"),
            RParen,
            LBrace,
            Return,
            True,
            Semicolon,
            RBrace,
            Else,
            LBrace,
            Return,
            False,
            Semicolon,
            RBrace,
            int("10"),
            Eq,
            int("10"),
            Semicolon,
            int("10"),
            NotEq,
            int("9"),
            Semicolon,
            Eof,
            Eof,
        ];
        let mut l = Lexer::new(input);

        for tt in &tests {
            let tok = l.next_token();
            assert_eq!(tt, &tok);
        }
    }
}
