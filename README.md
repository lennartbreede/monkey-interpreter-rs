# monkey-interpreter-rs

[![status-badge](https://ci.codeberg.org/api/badges/18565/status.svg)](https://ci.codeberg.org/repos/18565)

An interpreter for the Monkey programming language, written in Rust while working through Thorsten Ball's [*Writing an Interpreter in Go*](https://interpreterbook.com).

The goal is a faithful port of the book's interpreter, written as idiomatic Rust rather than a line-by-line translation of the Go code: enums and `match` instead of interfaces and type switches, `Result` and `?` instead of collected error strings, `Option` instead of sentinel values.

## Status

- [x] Lexer
- [x] Parser (Pratt parsing)
- [ ] Evaluator (in progress)
- [ ] Extensions: strings, built-in functions, arrays, hashes
- [ ] Macro system (the "Lost Chapter")

## Usage

Requires Rust 1.85 or newer (edition 2024). No dependencies outside the standard library.

Start the REPL:

```sh
cargo run
```

The REPL evaluates each line you type. While the evaluator is in progress, it handles integer and boolean literals; parse errors are reported for any input.

Run the tests:

```sh
cargo test
```

## Repository

The main repository lives on [Codeberg](https://codeberg.org/breede/monkey-interpreter-rs). The [GitHub repository](https://github.com/lennartbreede/monkey-interpreter-rs) is a mirror.

## License

[MIT](LICENSE)
