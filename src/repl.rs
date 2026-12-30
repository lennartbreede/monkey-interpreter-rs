use std::io::{self, BufRead, Write};

use rustyline::DefaultEditor;
use rustyline::error::ReadlineError;

use crate::environment::{self, Env};
use crate::evaluator::{define_macros, eval, expand_macros};
use crate::lexer::Lexer;
use crate::object::Object;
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

        eval_line(&line, &env, &macro_env, &mut output)?;
    }
}

/// Runs the read-eval-print loop on the terminal, like [`run`], but with line
/// editing and history: the arrow keys move through the line and earlier
/// lines, Ctrl-R searches them. Ctrl-C discards the current line, Ctrl-D ends
/// the session.
///
/// # Errors
///
/// Returns an error if the terminal can't be read from or written to.
/// Monkey errors are printed, not returned.
pub fn run_interactive() -> io::Result<()> {
    let mut editor = DefaultEditor::new().map_err(io::Error::other)?;
    let mut output = io::stdout();

    let env = environment::new_shared();
    let macro_env = environment::new_shared();
    loop {
        let line = match editor.readline(PROMPT) {
            Ok(line) => line,
            Err(ReadlineError::Interrupted) => continue,
            Err(ReadlineError::Eof) => return writeln!(output),
            Err(error) => return Err(io::Error::other(error)),
        };
        editor
            .add_history_entry(line.as_str())
            .map_err(io::Error::other)?;

        eval_line(&line, &env, &macro_env, &mut output)?;
    }
}

/// Parses, expands and evaluates one line, and writes its result or its
/// errors to `output`.
fn eval_line(line: &str, env: &Env, macro_env: &Env, output: &mut impl Write) -> io::Result<()> {
    let mut parser = Parser::new(Lexer::new(line.trim_end()));
    match parser.parse_program() {
        Ok(program) => {
            let program = define_macros(program, macro_env);
            let program = match expand_macros(program, macro_env) {
                Ok(program) => program,
                Err(error) => return writeln!(output, "error: {error}"),
            };
            match eval(&program, env) {
                Ok(Some(Object::Null)) | Ok(None) => {}
                Ok(Some(result)) => writeln!(output, "{result}")?,
                Err(error) => writeln!(output, "error: {error}")?,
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
    Ok(())
}
