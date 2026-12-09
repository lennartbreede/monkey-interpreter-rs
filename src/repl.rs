use std::io::{self, BufRead, Write};

use crate::{lexer::Lexer, parser::Parser};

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

pub fn start(mut input: impl BufRead, mut output: impl Write) -> io::Result<()> {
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
        let program = parser.parse_program();
        match program {
            Ok(program) => {
                for statement in program.statements {
                    writeln!(output, "{statement}")?;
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
