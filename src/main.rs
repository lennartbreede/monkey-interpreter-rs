use std::io::{self, IsTerminal};
use std::process::ExitCode;
use std::{env, fs, thread};

use monkey::{repl, script};

/// The evaluator recurses once per Monkey call, so the evaluator's call depth
/// limit (1,000 calls, about 40 MiB in debug builds) needs more stack than the
/// main thread gets from the OS (8 MiB on macOS and Linux). The REPL and
/// scripts both run on a thread with this much stack.
const STACK_SIZE: usize = 256 * 1024 * 1024;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let thread = thread::Builder::new()
        .name("monkey".to_string())
        .stack_size(STACK_SIZE)
        .spawn(move || match args.as_slice() {
            [] => run_repl(),
            [flag] if flag == "--version" || flag == "-V" => {
                println!("monkey {}", env!("CARGO_PKG_VERSION"));
                ExitCode::SUCCESS
            }
            [path] => run_file(path),
            _ => {
                eprintln!("usage: monkey [--version] [file]");
                ExitCode::FAILURE
            }
        });
    match thread {
        Ok(thread) => thread.join().expect("the Monkey thread panicked"),
        Err(error) => {
            eprintln!("error: cannot start the interpreter: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Starts the REPL: with line editing on a terminal, line by line otherwise
/// (piped input).
fn run_repl() -> ExitCode {
    let user = env::var("USER").unwrap_or_else(|_| "there".to_string());
    println!("Hello {user}! This is the Monkey programming language!");
    println!("Feel free to type in commands");

    let result = if io::stdin().is_terminal() {
        repl::run_interactive()
    } else {
        repl::run(io::stdin().lock(), io::stdout().lock())
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Runs the file at `path` as one program. Errors go to stderr, one
/// `error: …` line each, so a script's own output stays separate.
fn run_file(path: &str) -> ExitCode {
    let source = match fs::read_to_string(path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("error: cannot read `{path}`: {error}");
            return ExitCode::FAILURE;
        }
    };
    match script::run(&source) {
        Ok(()) => ExitCode::SUCCESS,
        Err(script::Error::Parse(errors)) => {
            for error in errors {
                eprintln!("error: {error}");
            }
            ExitCode::FAILURE
        }
        Err(script::Error::Eval(error)) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
