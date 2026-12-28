use std::io::{self, BufRead, Write};

use crate::ast::Statement;
use crate::environment;
use crate::evaluator::{define_macros, eval, expand_macros};
use crate::lexer::Lexer;
use crate::parser::Parser;

const PROMPT: &str = ">> ";
const MONKEY_FACE: &str = r#"            __,__
   .--.  .-"     "-.  .--.
  / .. \/  .-. .-.  \/ .. \
 | |  '|  /   Y   \  |'  | |
 | \   \  \ 0 | 0 /  /   / |
  \ '- ,\.-"""""""-./, -' /
   ''-' /_   ^ ^   _\ '-''
       |  \._   _./  |
       \   \ '~' /   /
        '._ '-=-' _.'
           '-----'"#;

/// Runs the read-eval-print loop: reads lines from `input` until end of
/// input, and writes each result, evaluation error or parse error to
/// `output`. All lines share one environment, so `let` bindings persist, and
/// one macro environment, so macros defined on one line expand on later ones.
///
/// # Errors
///
/// Returns an error if reading from `input` or writing to `output` fails.
/// Monkey errors are printed, not returned.
pub fn run(mut input: impl BufRead, mut output: impl Write) -> io::Result<()> {
    let mut line = String::new();

    let env = environment::new_shared();
    let macro_env = environment::new_shared();
    loop {
        write!(output, "{PROMPT}")?;
        output.flush()?;

        line.clear();
        if input.read_line(&mut line)? == 0 {
            writeln!(output)?;
            return Ok(());
        }

        let mut parser = Parser::new(Lexer::new(line.trim_end()));
        match parser.parse_program() {
            Ok(program) => {
                let program = define_macros(program, &macro_env);
                let program = match expand_macros(program, &macro_env) {
                    Ok(program) => program,
                    Err(error) => {
                        writeln!(output, "error: {error}")?;
                        continue;
                    }
                };
                if program.statements.is_empty() {
                    continue;
                }
                match eval(&program, &env) {
                    Ok(result) => {
                        if !matches!(program.statements.last(), Some(Statement::Let { .. })) {
                            writeln!(output, "{result}")?;
                        }
                    }
                    Err(error) => {
                        writeln!(output, "error: {error}")?;
                    }
                }
            }
            Err(errors) => {
                writeln!(output, "{MONKEY_FACE}")?;
                writeln!(output, "Woops! We ran into some monkey business here!")?;
                writeln!(output, " parser errors:")?;
                for error in errors {
                    writeln!(output, "\t{error}")?;
                }
            }
        }
    }
}
