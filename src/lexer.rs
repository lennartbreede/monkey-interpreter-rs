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
            _ if is_letter(ch) => {
                let word = self.read_identifier();
                return Token::keyword(&word).unwrap_or(Token::Ident(word));
            }
            _ if ch.is_ascii_digit() => {
                let number = self.read_number();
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

    fn read_identifier(&mut self) -> String {
        let start = self.position;
        while self.current().is_some_and(is_letter) {
            self.advance();
        }
        self.input[start..self.position].iter().collect()
    }

    fn read_number(&mut self) -> String {
        let start = self.position;
        while self.current().is_some_and(|c| c.is_ascii_digit()) {
            self.advance();
        }
        self.input[start..self.position].iter().collect()
    }

    fn read_string(&mut self) -> Token {
        self.advance(); // opening quote
        let start = self.position;
        while self.current().is_some_and(|c| c != '"') {
            self.advance();
        }
        let contents = self.input[start..self.position].iter().collect();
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

fn is_letter(c: char) -> bool {
    matches!(c, 'A'..='Z' | 'a'..='z' | '_')
}

#[cfg(test)]
mod tests {
    use super::Token::*;
    use super::*;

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
"#;

        let ident = |s: &str| Ident(s.to_string());
        let int = |s: &str| Int(s.to_string());
        let string = |s: &str| Str(s.to_string());

        let expected = [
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
            Fn,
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
            string("foobar"),
            string("foo bar"),
            LBracket,
            int("1"),
            Comma,
            int("2"),
            RBracket,
            Semicolon,
            LBrace,
            string("foo"),
            Colon,
            string("bar"),
            RBrace,
            Eof,
            Eof,
        ];
        let mut lexer = Lexer::new(input);
        for (i, expected_token) in expected.iter().enumerate() {
            let token = lexer.next_token();
            assert_eq!(&token, expected_token, "token {i}");
        }
    }

    #[test]
    fn illegal_characters() {
        let tokens: Vec<_> = Lexer::new("@ 1").collect();
        assert_eq!(tokens, [Illegal('@'), Int("1".to_string())]);
    }

    #[test]
    fn unterminated_string() {
        let input = r#""foo"#;
        let lexer = Lexer::new(input);
        let tokens: Vec<_> = lexer.collect();
        assert_eq!(tokens, &[Token::UnterminatedString("foo".to_string())])
    }
}
