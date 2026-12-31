use crate::token::Token;

#[derive(Debug)]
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

    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace();

        let Some(ch) = self.current() else {
            return Token::Eof;
        };

        let token = match ch {
            '=' if self.peek() == Some('=') => {
                self.advance();
                Token::Eq
            }
            '=' => Token::Assign,
            '+' => Token::Plus,
            '-' => Token::Minus,
            '!' if self.peek() == Some('=') => {
                self.advance();
                Token::NotEq
            }
            '!' => Token::Bang,
            '/' => Token::Slash,
            '*' => Token::Asterisk,
            '<' => Token::Lt,
            '>' => Token::Gt,
            ';' => Token::Semicolon,
            ',' => Token::Comma,
            ':' => Token::Colon,
            '(' => Token::LParen,
            ')' => Token::RParen,
            '{' => Token::LBrace,
            '}' => Token::RBrace,
            '[' => Token::LBracket,
            ']' => Token::RBracket,
            '"' => return self.read_string(),
            _ if is_identifier_start(ch) => {
                let word = self.read_while(is_identifier_continue);
                return Token::lookup(&word).unwrap_or(Token::Ident(word));
            }
            _ if ch.is_ascii_digit() => {
                let number = self.read_while(|c| c.is_ascii_digit());
                return Token::Int(number);
            }
            _ => Token::Illegal(ch),
        };

        self.advance();
        token
    }

    fn skip_whitespace(&mut self) {
        while self.current().is_some_and(|c| c.is_ascii_whitespace()) {
            self.advance();
        }
    }

    fn read_while(&mut self, predicate: fn(char) -> bool) -> String {
        let start = self.position;
        while self.current().is_some_and(predicate) {
            self.advance();
        }
        self.input[start..self.position].iter().collect()
    }

    fn read_string(&mut self) -> Token {
        self.advance(); // opening quote
        let contents = self.read_while(|c| c != '"');
        if self.current().is_none() {
            return Token::UnterminatedString(contents);
        }
        self.advance(); // closing quote
        Token::Str(contents)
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
}

impl Iterator for Lexer {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        match self.next_token() {
            Token::Eof => None,
            token => Some(token),
        }
    }
}

/// Can start an identifier: a letter or `_`.
fn is_identifier_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

/// Can continue an identifier: anything that can start one, or a digit.
fn is_identifier_continue(c: char) -> bool {
    is_identifier_start(c) || c.is_ascii_digit()
}

#[cfg(test)]
mod tests {
    use super::Token as T;
    use super::*;

    #[track_caller]
    fn assert_lexes(cases: &[(&str, &[Token])]) {
        for (input, expected) in cases {
            let tokens: Vec<_> = Lexer::new(input).collect();
            assert_eq!(&tokens, expected, "input: {input}");
        }
    }

    fn ident(name: &str) -> Token {
        T::Ident(name.to_string())
    }

    fn int(literal: &str) -> Token {
        T::Int(literal.to_string())
    }

    #[test]
    fn next_token() {
        let input = r#"let five = 5;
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
"foobar"
"foo bar"
[1, 2];
{"foo": "bar"}
macro(x, y) { x + y; };
"#;

        let string = |s: &str| T::Str(s.to_string());

        let expected = [
            T::Let,
            ident("five"),
            T::Assign,
            int("5"),
            T::Semicolon,
            T::Let,
            ident("ten"),
            T::Assign,
            int("10"),
            T::Semicolon,
            T::Let,
            ident("add"),
            T::Assign,
            T::Fn,
            T::LParen,
            ident("x"),
            T::Comma,
            ident("y"),
            T::RParen,
            T::LBrace,
            ident("x"),
            T::Plus,
            ident("y"),
            T::Semicolon,
            T::RBrace,
            T::Semicolon,
            T::Let,
            ident("result"),
            T::Assign,
            ident("add"),
            T::LParen,
            ident("five"),
            T::Comma,
            ident("ten"),
            T::RParen,
            T::Semicolon,
            T::Bang,
            T::Minus,
            T::Slash,
            T::Asterisk,
            int("5"),
            T::Semicolon,
            int("5"),
            T::Lt,
            int("10"),
            T::Gt,
            int("5"),
            T::Semicolon,
            T::If,
            T::LParen,
            int("5"),
            T::Lt,
            int("10"),
            T::RParen,
            T::LBrace,
            T::Return,
            T::True,
            T::Semicolon,
            T::RBrace,
            T::Else,
            T::LBrace,
            T::Return,
            T::False,
            T::Semicolon,
            T::RBrace,
            int("10"),
            T::Eq,
            int("10"),
            T::Semicolon,
            int("10"),
            T::NotEq,
            int("9"),
            T::Semicolon,
            string("foobar"),
            string("foo bar"),
            T::LBracket,
            int("1"),
            T::Comma,
            int("2"),
            T::RBracket,
            T::Semicolon,
            T::LBrace,
            string("foo"),
            T::Colon,
            string("bar"),
            T::RBrace,
            T::Macro,
            T::LParen,
            ident("x"),
            T::Comma,
            ident("y"),
            T::RParen,
            T::LBrace,
            ident("x"),
            T::Plus,
            ident("y"),
            T::Semicolon,
            T::RBrace,
            T::Semicolon,
            T::Eof,
            T::Eof,
        ];
        let mut lexer = Lexer::new(input);
        for (i, expected_token) in expected.iter().enumerate() {
            let token = lexer.next_token();
            assert_eq!(&token, expected_token, "token {i}");
        }
    }

    #[test]
    fn identifiers() {
        assert_lexes(&[
            ("foo", &[ident("foo")]),
            ("foo1", &[ident("foo1")]),
            ("a1b2", &[ident("a1b2")]),
            ("x_2", &[ident("x_2")]),
            ("let2", &[ident("let2")]),
            ("fn1", &[ident("fn1")]),
            ("1foo", &[int("1"), ident("foo")]),
            ("foo 1", &[ident("foo"), int("1")]),
            ("foo1+2", &[ident("foo1"), T::Plus, int("2")]),
            (
                "let foo1 = 1;",
                &[T::Let, ident("foo1"), T::Assign, int("1"), T::Semicolon],
            ),
        ]);
    }

    #[test]
    fn illegal_characters() {
        let tokens: Vec<_> = Lexer::new("@ 1").collect();
        assert_eq!(tokens, [T::Illegal('@'), T::Int("1".to_string())]);
    }

    #[test]
    fn unterminated_string() {
        let input = r#""foo"#;
        let lexer = Lexer::new(input);
        let tokens: Vec<_> = lexer.collect();
        assert_eq!(tokens, &[T::UnterminatedString("foo".to_string())]);
    }
}
