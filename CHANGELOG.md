# Changelog

All notable changes to this project. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses [Semantic Versioning](https://semver.org/): the Monkey language, the REPL and the `monkey` command are what is versioned.

## [Unreleased]

### Added

- `monkey --version` (or `-V`) prints the version, e.g. `monkey 1.2.0`.

### Fixed

- Identifiers can contain digits after the first character: `let foo1 = 1;` used to fail with ``expected `=`, found `1` ``. A digit at the start still begins a number, so `1foo` is `1` followed by `foo`.

## [1.2.0] - 2026-12-30

### Added

- Running a file: `monkey script.monkey` runs the whole file as one program, so definitions can span several lines. It prints only what `puts` prints, reports errors on stderr and exits with a failure status if the file can't be read, doesn't parse, or fails while running. Any other arguments print `usage: monkey [file]`.
- Example programs in [`examples/`](examples): the book's `map`, `reduce`, closures, hashes and the `unless` macro.

### Changed

- The REPL no longer prints `null`, like Python's REPL with `None`: `puts("hi")` shows only `hi`, and `{}["a"]` or `if (true) { let x = 1; }` show nothing. `null` inside arrays and hashes is still shown, and `puts(x)` prints it.

## [1.1.0] - 2026-12-28

### Added

- Line editing and history in the REPL (via [rustyline](https://crates.io/crates/rustyline)): the arrow keys edit the line and bring back earlier ones, Ctrl-R searches them, Ctrl-C discards the current line, Ctrl-D quits. Piped input works as before.
- A `monkey` command: `cargo install --path .` installs it.

### Changed

- The binary is called `monkey` instead of `monkey-interpreter-rs`.
- No fixed minimum Rust version anymore: a recent stable Rust is required, which is what CI tests.

## [1.0.0] - 2026-12-28

### Changed

- Division by zero and integer overflow (`+`, `-`, `*`, `/`, unary `-`) are errors (`cannot divide 1 by 0`, ``operation `9223372036854775807 + 1` would overflow``) instead of crashing the REPL or silently wrapping around.
- At most 1,000 function calls can be running at once; one more is an error (`maximum call depth of 1000 exceeded`) instead of a stack overflow that crashes the REPL. This includes recursion.

### Fixed

- A line whose last statement is a `let` that never runs printed nothing: `return 7; let x = 1;` now prints `7`.

### Known limitations

- Extremely deep nesting in the input (tens of thousands of brackets or `-` signs) still overflows the stack.

## [0.2.0] - 2026-12-27

The book is complete, including the Lost Chapter.

### Added

- Macros: `quote` and `unquote`, macro literals (`macro(x, y) { … }`), and macro expansion before evaluation. Macros defined on one REPL line can be used on later ones.
- `unquote` converts strings, arrays and hashes back into code, not only integers and booleans.
- Errors instead of crashes or silent fallbacks: `quote`/`unquote` with the wrong number of arguments, `unquote` of `null` or a function, and a macro that doesn't return a quote (`expected quote, found integer`).

## [0.1.1] - 2026-12-26

### Changed

- Internal refactors before the macro chapter, with no change in behaviour: one AST type for programs and blocks, evaluating syntax (`eval_*`) separated from computing on values (`apply_*`), match arms and parser functions in a consistent order, and consistent names.

## [0.1.0] - 2026-12-19

The interpreter from *Writing an Interpreter in Go*, chapters 1–4: lexer, Pratt parser, tree-walking evaluator and REPL.

### Added

- Integers, booleans, strings, arrays and hashes; prefix and infix operators; `if`/`else`; `let`; `return`; functions, closures and higher-order functions.
- The built-in functions `len`, `first`, `last`, `rest`, `push` and `puts`.
- A REPL in which bindings persist from one line to the next.

### Deviations from the book

- All syntax errors of a line are reported at once, with rustc-style messages (``expected `=`, found `5` ``), and unterminated strings are an error.
- Runtime errors instead of `null` or silent wrong results: calling with the wrong number of arguments, indexing out of bounds or with the wrong type, and unsupported hash keys.
- `==` compares strings and arrays by value; functions compare by identity.
- Strings display with quotes (`"hello"`), so `[1, "1"]` stays unambiguous; `puts` prints them without.
- `len` counts characters, not bytes.
- The REPL runs on a thread with a larger stack, so deeper recursion works.

[Unreleased]: https://codeberg.org/breede/monkey-interpreter-rs/compare/v1.2.0...main
[1.2.0]: https://codeberg.org/breede/monkey-interpreter-rs/compare/v1.1.0...v1.2.0
[1.1.0]: https://codeberg.org/breede/monkey-interpreter-rs/compare/v1.0.0...v1.1.0
[1.0.0]: https://codeberg.org/breede/monkey-interpreter-rs/compare/v0.2.0...v1.0.0
[0.2.0]: https://codeberg.org/breede/monkey-interpreter-rs/compare/v0.1.1...v0.2.0
[0.1.1]: https://codeberg.org/breede/monkey-interpreter-rs/compare/v0.1.0...v0.1.1
[0.1.0]: https://codeberg.org/breede/monkey-interpreter-rs/src/tag/v0.1.0
