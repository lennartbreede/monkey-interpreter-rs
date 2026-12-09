use std::io::{self, BufRead, Write};

use crate::{evaluator::eval, lexer::Lexer, object::Object, parser::Parser};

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
            Ok(program) => match eval(&program) {
                Ok(result) => {
                    if result != Object::Null {
                        writeln!(output, "{result}")?;
                    }
                }
                Err(_) => todo!(),
            },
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
