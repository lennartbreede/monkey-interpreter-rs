use std::io::{self, BufRead, Write};

use crate::lexer::Lexer;

const PROMPT: &str = ">> ";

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

        for token in Lexer::new(&line) {
            writeln!(output, "{token:?}")?;
        }
    }
}
