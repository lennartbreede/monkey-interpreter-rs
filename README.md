# monkey-interpreter-rs

[![status-badge](https://ci.codeberg.org/api/badges/18565/status.svg)](https://ci.codeberg.org/repos/18565)

An interpreter for the Monkey programming language, written in Rust while working through Thorsten Ball's [*Writing an Interpreter in Go*](https://interpreterbook.com).

The goal is a faithful port of the book's interpreter, written as idiomatic Rust rather than a line-by-line translation of the Go code: enums and `match` instead of interfaces and type switches, `Result` and `?` instead of collected error strings, `Option` instead of sentinel values.

## Status

- [x] Lexer
- [x] Parser (Pratt parsing)
- [x] Evaluator
- [x] Extensions: strings, built-in functions, arrays, hashes
- [x] Macro system (the "Lost Chapter")

What changed in each version is in the [changelog](CHANGELOG.md).

## Usage

Requires a recent stable Rust (edition 2024). One dependency: [rustyline](https://crates.io/crates/rustyline), for line editing in the REPL.

Start the REPL:

```sh
cargo run
```

Or install the `monkey` command (into `~/.cargo/bin`) and start it from anywhere:

```sh
cargo install --path .
monkey
```

`monkey --version` (or `-V`) shows which version is installed.

The REPL evaluates each line you type: integers, booleans, strings, arrays and hashes, conditionals, `let` bindings, functions and closures, and the built-in functions `len`, `first`, `last`, `rest`, `push` and `puts`. Bindings persist from one line to the next. Parse errors and evaluation errors are reported without ending the session. In a terminal, the arrow keys edit the line and bring back earlier ones, Ctrl-R searches them, Ctrl-C discards the current line and Ctrl-D quits.

```
>> let newAdder = fn(x) { fn(y) { x + y } };
>> let addTwo = newAdder(2);
>> addTwo(3)
5
>> let people = [{"name": "Alice", "age": 24}, {"name": "Anna", "age": 28}];
>> people[1]["name"]
"Anna"
```

Functions are values, so higher-order functions can be built from the built-ins. This `map` comes from the book:

```
let map = fn(arr, f) {
  let iter = fn(arr, accumulated) {
    if (len(arr) == 0) {
      accumulated
    } else {
      iter(rest(arr), push(accumulated, f(first(arr))));
    }
  };
  iter(arr, []);
};
```

The REPL reads one line at a time, so enter the definition on a single line. Then:

```
>> map([1, 2, 3], fn(x) { x * 2 })
[2, 4, 6]
```

### Run a file

Give `monkey` a file to run it as one program, across as many lines as it needs:

```sh
monkey examples/map.monkey     # or: cargo run -- examples/map.monkey
```

[`examples/map.monkey`](examples/map.monkey) is the `map` above, followed by `puts(map([1, 2, 3], fn(x) { x * 2 }))`, so it prints `[2, 4, 6]`. The other files in [`examples/`](examples) show closures, hashes, a `reduce` and the `unless` macro from the book. A file prints only what it prints with `puts`; unlike the REPL, it doesn't show the values of its lines. Errors go to stderr, one `error: …` line each (every syntax error at once; evaluation stops at the first error), and `monkey` then exits with a failure status.

### Tests



```sh
cargo test
```

## Known limitations

- At most 1,000 function calls can be running at once; one more is an error (`maximum call depth of 1000 exceeded`) instead of a crash. This includes recursion, so the recursive `map` above works on arrays of up to about 1,000 elements.
- Extremely deep nesting in the input, such as tens of thousands of nested brackets or `-` signs, overflows the stack and aborts the interpreter. Realistic code is nowhere near that deep.

## Repository

The main repository lives on [Codeberg](https://codeberg.org/breede/monkey-interpreter-rs). The [GitHub repository](https://github.com/lennartbreede/monkey-interpreter-rs) is a mirror.

## License

[MIT](LICENSE)
