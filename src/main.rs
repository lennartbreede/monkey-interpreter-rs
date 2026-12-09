use std::io;

use monkey::repl;

fn main() -> io::Result<()> {
    let user = std::env::var("USER").unwrap_or_else(|_| "there".to_string());
    println!("Hello {user}! This is the Monkey programming language!");
    println!("Feel free to type in commands");

    repl::run(io::stdin().lock(), io::stdout().lock())
}
