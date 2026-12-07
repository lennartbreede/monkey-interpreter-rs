use std::io;

use monkey_interpreter_rs::repl;

fn main() -> io::Result<()> {
    let user = std::env::var("USER").unwrap_or_else(|_| "there".to_string());
    println!("Hello {user}! This is the Monkey programming language!");
    println!("Feel free to type in commands");

    repl::start(io::stdin().lock(), io::stdout().lock())
}
