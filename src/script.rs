use crate::environment;
use crate::evaluator::{EvalError, define_macros, eval, expand_macros};
use crate::lexer::Lexer;
use crate::parser::{ParseError, Parser};

/// Why a script failed.
#[derive(Debug, PartialEq)]
pub enum Error {
    /// The script doesn't parse; every syntax error at once, like the REPL.
    Parse(Vec<ParseError>),
    /// Expanding a macro or evaluating the script failed.
    Eval(EvalError),
}

impl From<EvalError> for Error {
    fn from(error: EvalError) -> Self {
        Error::Eval(error)
    }
}

/// Runs `source` as one whole program: parses it, defines and expands its
/// macros, and evaluates it, each in a fresh environment. The program's
/// final value is discarded; a script only prints what it prints with
/// `puts`.
///
/// # Errors
///
/// Returns [`Error::Parse`] with every syntax error if `source` doesn't
/// parse, and [`Error::Eval`] if expanding a macro or evaluating fails.
/// Evaluation stops at the first error.
pub fn run(source: &str) -> Result<(), Error> {
    let program = Parser::new(Lexer::new(source))
        .parse_program()
        .map_err(Error::Parse)?;
    let macro_env = environment::new_shared();
    let program = define_macros(program, &macro_env);
    let program = expand_macros(program, &macro_env)?;
    eval(&program, &environment::new_shared())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::object::Object;
    use crate::token::Token;

    #[track_caller]
    fn assert_runs(cases: &[&str]) {
        for input in cases {
            assert_eq!(run(input), Ok(()), "input: {input}");
        }
    }

    #[track_caller]
    fn assert_run_errors(cases: &[(&str, Error)]) {
        for (input, expected) in cases {
            assert_eq!(&run(input).unwrap_err(), expected, "input: {input}");
        }
    }

    #[test]
    fn scripts() {
        assert_runs(&[
            "",
            "let x = 1;",
            "1 + 1",
            "let add = fn(a, b) {\n  a + b\n};\nadd(1, 2);",
            "return 7; 1 / 0",
            "let unless = macro(c, a, b) {\n  quote(if (!(unquote(c))) { unquote(a) } else { unquote(b) })\n};\nunless(false, 1, 1 / 0);",
        ]);
        assert_run_errors(&[
            (
                "let x = ;\nlet = 5;",
                Error::Parse(vec![
                    ParseError::ExpectedExpression {
                        found: Token::Semicolon,
                    },
                    ParseError::ExpectedIdentifier {
                        found: Token::Assign,
                    },
                ]),
            ),
            ("1 / 0", Error::Eval(EvalError::DivisionByZero(1))),
            (
                "let x = 1 / 0;\nundefined",
                Error::Eval(EvalError::DivisionByZero(1)),
            ),
            (
                "let m = macro() { 1 };\nm()",
                Error::Eval(EvalError::ExpectedQuote {
                    found: Object::Integer(1),
                }),
            ),
        ]);
    }
}
