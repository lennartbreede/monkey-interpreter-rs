use std::{io, thread};

use monkey::repl;

/// The evaluator recurses once per Monkey call, so deep recursion needs more
/// stack than the main thread gets from the OS (8 MiB on macOS and Linux).
const STACK_SIZE: usize = 256 * 1024 * 1024;

fn main() -> io::Result<()> {
    let user = std::env::var("USER").unwrap_or_else(|_| "there".to_string());
    println!("Hello {user}! This is the Monkey programming language!");
    println!("Feel free to type in commands");

    thread::Builder::new()
        .name("repl".to_string())
        .stack_size(STACK_SIZE)
        .spawn(|| repl::run(io::stdin().lock(), io::stdout().lock()))?
        .join()
        .expect("the REPL thread panicked")
}
