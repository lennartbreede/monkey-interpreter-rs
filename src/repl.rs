use std::io::{self, BufRead, Write};

use crate::evaluator::eval;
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

pub fn run(mut input: impl BufRead, mut output: impl Write) -> io::Result<()> {
    let mut line = String::new();

    loop {
        write!(output, "{PROMPT}")?;
        output.flush()?;

        line.clear();
        if input.read_line(&mut line)? == 0 {
            writeln!(output)?;
            return Ok(());
        }

        let mut parser = Parser::new(Lexer::new(&line));
        match parser.parse_program() {
            Ok(program) => {
                if program.statements.is_empty() {
                    continue;
                }
                match eval(&program) {
                    Ok(result) => writeln!(output, "{result}")?,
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
