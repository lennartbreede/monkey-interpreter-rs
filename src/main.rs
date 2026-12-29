use std::io::{self, IsTerminal};
use std::thread;

use monkey::repl;

/// The evaluator recurses once per Monkey call, so the evaluator's call depth
/// limit (1,000 calls, about 40 MiB in debug builds) needs more stack than the
/// main thread gets from the OS (8 MiB on macOS and Linux).
const STACK_SIZE: usize = 256 * 1024 * 1024;

fn main() -> io::Result<()> {
    let user = std::env::var("USER").unwrap_or_else(|_| "there".to_string());
    println!("Hello {user}! This is the Monkey programming language!");
    println!("Feel free to type in commands");

    thread::Builder::new()
        .name("repl".to_string())
        .stack_size(STACK_SIZE)
        .spawn(|| {
            if io::stdin().is_terminal() {
                repl::run_interactive()
            } else {
                repl::run(io::stdin().lock(), io::stdout().lock())
            }
        })?
        .join()
        .expect("the REPL thread panicked")
}
