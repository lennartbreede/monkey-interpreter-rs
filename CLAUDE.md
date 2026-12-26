# Monkey interpreter in Rust

A Rust port of the Monkey interpreter from Thorsten Ball's *Writing an Interpreter in Go*.

## Who writes what

- **The user writes the code by hand.** This is a learning project, hosted on Codeberg, whose Terms of Use (§ 2 (1) 7) forbid projects that mostly consist of AI-written code. Keep AI-written code in the repo minimal.
- **Default: never write code into the user's files.** Review, explain, give hints, and show snippets in chat for the user to type themselves.
- **Writing directly into files only on explicit request**, and then only for tedious work (large `match` statements, big test tables, repetitive boilerplate). Never for lexer/parser/evaluator logic.
- Non-code edits are fine when asked (e.g. reordering existing functions, `CLAUDE.md` itself).
- **When the user is stuck: hints and pointers first.** Escalate to more concrete help (sketches, then code in chat) only if they ask or remain stuck.
- **Never commit (or push).** The user makes every commit themselves; suggest a commit message instead. If the user ever asks Claude to commit, double-check with them before doing it.

## Feedback rules

When the user asks for feedback:

- **Point out Go-isms** and show the idiomatic Rust alternative. Examples:
  - `(value, error)` / sentinel values / `nil` checks → `Result` / `Option` and `?`
  - collecting `errors: Vec<String>` on the parser → **decided (see Design decisions)**
  - interfaces + type switches / downcasting (`Node`, `Statement`, `Expression`, `Object`) → `enum`s with `match`
  - `String()` methods → `impl fmt::Display`
  - `ch == 0` / sentinel characters → `Option<char>`
  - constructors named `New` → `new` / `Default` / `From`
  - stringly-typed token kinds → enum variants carrying data (`Token::Ident(String)`, `Token::Int(String)`)
  - Go-style tests → `#[cfg(test)] mod tests`, `assert_eq!`, table tests as arrays of tuples
- Also flag real bugs, `unwrap()`s that should be errors, needless `clone()`s that hide ownership confusion, and non-idiomatic naming/structure.
- Keep feedback prioritized: correctness → idiom → structure → style. Don't nitpick formatting (`cargo fmt`/`clippy` handle that).

## Do NOT push premature optimization

The user tends toward premature optimization. **Priority is finishing the book.**

- Owned `String`s are fine (`Token::Ident("foo".to_string())`). Don't suggest `&str` lifetimes, `Cow`, string interning, arenas, `Rc<str>`, `SmallVec`, etc.
- Cloning AST nodes / environments is fine where it keeps things simple.
- If the user starts down an optimization path, gently point it out and suggest deferring it.
- Exception: `Rc<RefCell<Environment>>` (or equivalent) is a correctness need for closures in the evaluator, not an optimization.

## Conventions

- Rust edition 2024, **standard library only**. Exception planned: `rustyline` for the REPL, added after the book is done.
- Scope: *Writing an Interpreter in Go* only (incl. the Lost Chapter on macros). The compiler book will be a separate copy of this project later.
- **Tests:** one test per feature, named after the feature and with the same name across modules, so `cargo test hashes` runs the parser and evaluator tests for hashes together. Each test is a table of input/expected pairs run by an `assert_*` helper with `#[track_caller]` (`assert_evals`, `assert_eval_errors`, `assert_parses`, `assert_parses_statements`), so a failure points at the test's line and names the input; one behaviour per row. A feature's error cases live in that feature's test as a second table; `error_propagation` only checks that errors stop evaluation and escape blocks and `return`s. New behaviour gets its own cases. No provenance comments ("from the book" / "not in the book"); deviations from the book are documented in Design decisions.
- Code must pass `cargo build`, `cargo test`, `cargo clippy`, and be `cargo fmt`-formatted.
- Mirror the book's chapter progression: lexer → parser (Pratt) → evaluator → extensions (strings, builtins, arrays, hashes) → macros (optional appendix).

## Design decisions

- **Parser errors (hybrid):** every fallible parse function returns `Result<_, ParseError>` and propagates with `?`; infallible ones (`parse_string`, `parse_boolean`) return a plain `Expression`, and `parse_prefix` wraps them in `Ok` (the book's uniform signature only exists for Go's function map). Only `parse_program` collects errors: on `Err` it pushes onto a `Vec`, skips ahead (e.g. to the next `;`), and continues, returning `Result<Program, Vec<ParseError>>`. Users see all syntax errors at once; no half-built `Program` on failure.
- `ParseError` is an `enum` with a hand-written `impl Display` (+ `impl std::error::Error`) producing rustc-style messages (``expected `=`, found `5` ``, `Eof` as "end of file"), deliberately deviating from the book. No `anyhow`/`thiserror`. Tests match on variants, not strings.
- **No value = `Object::Null`:** every program, statement and block evaluates to an `Object` (no `Option<Object>` mirroring Go's `nil`). Empty programs and `let` give `Object::Null`. The REPL skips empty input, prints nothing when the line's last statement is a `let` (like the book's `nil`), and otherwise prints every result, `null` included. Known deviation: a block ending in `let` (`if (true) { let x = 1; }`) prints `null` (the book prints nothing). Proper fix after the book: `Result<Option<Object>>` at the statement level (`let` → `None`), expressions stay `Object`, convert with `.unwrap_or(Object::Null)` where a block's value is used as an expression.
- **`return` and errors travel on the `Err` side:** the evaluator's internal `type Result<T, E = Unwind>` defaults to a private `enum Unwind { Return(Object), Error(EvalError) }`, so `?` propagates both through blocks, `if`s and expressions. `Object` holds only real values (no `ReturnValue`/`Error` variants). `eval` and `apply_function` catch `Unwind::Return`; the public `eval` returns `Result<Object, EvalError>`, written with the same alias (no `std::result::Result` in the evaluator). `impl From<EvalError> for Unwind` lets `?` convert (`Ok(apply_infix(…)?)`, `Err(EvalError::…(…).into())`) instead of `.map_err(Unwind::Error)`.
- **`Program` is `Block`:** `pub type Program = Block;` in `ast.rs`, so the AST has one statement list with one `Display`, and struct literals (`Program { statements }`) and field access keep working. The only difference is how `return` is handled: `eval` calls `eval_block` and catches `Unwind::Return` at the top level, while `eval_block` passes it on to the enclosing function. Side effect: `Debug` prints a program as `Block { statements: … }`.
- **`eval_*` vs. `apply_*`:** `eval_*(ast, env)` evaluates syntax and returns the internal `Result<_, Unwind>`; `apply_*(objects)` computes on finished values, never sees an `env`, and returns `Result<_, EvalError>` (or a plain `Object` when it can't fail, like `apply_not`), because computing on values can't `return`. The exception is `apply_function`, which returns `Unwind` because it runs a body. So every `eval_expression` arm is "evaluate the sub-expressions, then `Ok(apply_*(…)?)`" (`apply_index`, `apply_prefix`, `apply_infix`, `eval_call` → `apply_function`). The `apply_*` functions follow the arm order of `eval_expression` in the file.
- **Environment is shared from the start:** `type Env = Rc<RefCell<Environment>>`, passed as `&Env` to every `eval_*` function. `Environment { store, outer: Option<Env> }`; `get` falls back to `outer`, `set` is always local. The only constructors are `environment::new_shared()` and `environment::new_enclosed(outer)`; private fields, no `Default`/`new`, so an `Environment` only exists in shared form. `Debug` (variable names only) is hand-written because of the `Rc` cycle; there is no `PartialEq` (nothing compares environments, and a derived one would follow the cycle forever). Rule: evaluate first, then borrow briefly; never hold a `borrow_mut()` across an `eval_*` call.
- **Calls and lexical scope:** the arguments are evaluated in the **caller's** `env`; the body runs in `environment::new_enclosed(captured)`, where `captured` is the function's own environment (bind it as `env: captured` when destructuring, so it never shadows the caller's `env`). Regression test: `g` calling `f(b)` (the book's tests only call from the top level, where both environments are the same).
- **Arity:** calling with too many or too few arguments is `EvalError::WrongArgumentCount { expected, found }` ("expected 1 argument, found 2"), checked before the call environment is built (deviation: the book doesn't check).
- **Function equality:** functions compare by identity, like the book: `let a = fn(){}; a == a` is `true`, `fn(){} == fn(){}` and two separately defined identical functions are `false`. Implemented as `Object::Function(Rc<Function>)` with `struct Function { parameters, body, env }` in `object.rs` and a hand-written `PartialEq` for `Function` (`std::ptr::eq`); `Object` keeps its derived `PartialEq`. The `Rc` is what makes identity survive `Object::clone` (every `Environment::get` clones), so `Function` deliberately has no `Clone`. `eval_call` evaluates the callee and the arguments and dispatches; `apply_function(&Function, Vec<Object>)` checks the arity, binds the arguments in `environment::new_enclosed(captured)`, evaluates the body and catches `Unwind::Return`, so macro expansion can reuse it. `eval_call` binds the `Rc` (`Object::Function(callee) => apply_function(&callee, arguments)`, deref coercion gives the `&Function`); `apply_function` destructures with `let Function { parameters, body, env: captured } = callee;`. Tests compare a function's `parameters` and `body`, never the whole object.
- **String equality:** `==`/`!=` compare strings by value (`"a" == "a"` is `true`), unlike functions (identity). Deviation: the book only supports `+` on strings and makes `==` an error. It falls out of the generic `Eq`/`NotEq` arms in `apply_infix`.
- **Array equality:** `==`/`!=` compare arrays by value (`[1, 2] == [1, 2]` is `true`), via `Object`'s derived `PartialEq`. Arrays are immutable, so identity is unobservable except through `==`. Deviation: the book compares pointers (`false`), a side effect of Go, untested. Elements compare with Rust's `PartialEq`, not `apply_infix`: mixed types inside arrays give `false` (`[1] == ["a"]`), not `MismatchedTypes`; functions inside still compare by identity.
- **Equality across types:** `==`/`!=` on values of different types give `false`/`true` (`1 == true`, `{"a": 1}["b"] == 1`), matching the book, so a possibly-`null` value can be compared. Every other operator on mixed types is `EvalError::MismatchedTypes` (`5 + true`, `1 < true`). The arm order in `apply_infix` is deliberate: integer arm → string `+` → `Eq`/`NotEq` → the `mem::discriminant` mismatch guard → `UnsupportedInfixOperator`. Test: `equality`.
- **Indexing:** `left` is evaluated before `index`, then `apply_index(left, index)` matches both as a pair (`(Object::Array(array), Object::Integer(index))`, like `apply_infix`); anything else is `EvalError::UnsupportedIndex { left, index }` ("cannot index `integer` with `integer`"). An index `< 0` or `>= len` is `EvalError::IndexOutOfBounds(i64)` via `usize::try_from(index).ok().and_then(|i| array.get(i))`. Deviation: the book returns `null` for both.
- **Comma-separated lists:** `parse_list<T>(Delimiter, parse_item: impl Fn(&mut Self) -> Result<T, ParseError>)` parses parameters (`Self::expect_identifier`), arguments, arrays (`|parser| parser.parse_expression(Precedence::Lowest)`) and hashes (a closure parsing `key: value`). `enum Delimiter { Paren, Bracket, Brace }` (private to the parser, `Copy`) with a total `pair() -> (Token, Token)`, so mismatched pairs can't be written (no `Token::closing() -> Option<Token>`). Errors: `ParseError::ExpectedCommaOrClose { close, found }`.
- **Builtins:** `enum Builtin` (`Copy`, derived `PartialEq`, so `len == len` is `true`) lives in `object.rs` as data, with `lookup(name)` and `name()` side by side; `Object::Builtin(Builtin)` displays as `builtin function len`. The behavior lives in the private module `evaluator/builtins.rs`: `builtins::apply(builtin, &arguments) -> Result<Object, EvalError>` dispatches to one private fn per builtin, which checks count and types with a slice pattern (`[Object::Str(text)]`, `[other]`, `_`). Identifiers check the environment first, then `Builtin::lookup`, so builtins can be shadowed (`let len = 5;`). Wrong counts reuse `EvalError::WrongArgumentCount`; wrong types are `EvalError::UnsupportedArgument { builtin, found }` ("argument to `len` not supported, found `integer`"). `len` accepts strings and arrays (elements). Deviation: on strings, `len` counts characters (`chars().count()`), the book's Go counts bytes. `first`, `last`, `rest` take an array; `push(array, item)` returns a new array (arrays stay immutable). On an empty array, `first`/`last`/`rest` return `null` like the book, unlike indexing (`[][0]` is an error): `first` asks "is there anything?", indexing is an access that can go wrong. `rest` matches `[_, tail @ ..]`. The book's tests for these are only in its code download; the `map`/`reduce`/`sum` examples from its prose are tested in `higher_order_functions`. `puts` prints each argument on its own line (strings raw via `if let Object::Str(text)`, everything else via `Display`) and returns `null`, which the REPL prints, like the book.
- **Hashes:** the AST stores `Expression::Hash(Vec<(Expression, Expression)>)` in source order: keys are unevaluated at parse time (`{1 + 1: a, 2: b}` collide only at runtime), so no map and no key type in the AST; `parse_hash` reuses `parse_list(Delimiter::Brace, …)`. At runtime, `Object::Hash(HashMap<HashKey, Object>)` with `enum HashKey { Integer(i64), Boolean(bool), Str(String) }` (derives `Hash`, `Eq`) in `object.rs`, instead of the book's `HashKey { Type, Value uint64 }` + `HashPair` (Go maps compare pointers; FNV hashes can collide). Keys convert via `impl TryFrom<Object> for HashKey` with `type Error = Object` (the rejected object, so `object.rs` doesn't need `EvalError`), used in literals and lookups: `HashKey::try_from(…).map_err(EvalError::UnsupportedHashKey)?` ("hash key not supported, found `array`"). A missing key gives `null`, like the book and unlike array indexing: Monkey has no other way to check whether a key exists. `HashMap` iterates in random order, so `Display` tests use at most one pair (tests compare whole maps instead). The book's `TestStringHashKey` is not ported: the derive already compares by value. A function as key is tested with `matches!` (identity equality).
- **Strings display with quotes:** `Token::Str`, `Expression::Str`, `Object::Str` and `HashKey::Str` all print `"text"`, also at the REPL's top level (`>> "hello"` prints `"hello"`), so `[1, "1"]` and `{"a": a}` stay unambiguous; one rule, no "quotes only inside collections" context. No escaping: Monkey has no escape sequences, so a string never contains `"`. Deviation: the book prints strings without quotes. Tests: `display`, `operator_precedence`. `puts` prints strings without quotes (see Builtins), like `print` vs. `repr`; `Debug` stays derived (the Rust view for test failures), not a second Monkey representation.
- **Unterminated strings:** the lexer emits `Token::UnterminatedString(String)` (contents up to end of input) instead of lexing `"foo` as a normal string; `parse_prefix` turns it into `ParseError::UnterminatedString(String)` ("unterminated string `\"foo`").
- **Enum variants:** tuple variant when a single payload is obvious (`UnknownIdentifier(String)`, `Integer(i64)`), named fields otherwise.
- **Imports:** types are imported directly (`Env`, `Object`); free functions are called through their module (`environment::new_shared()`, `display::join(…)`), so the call site says what is created. `display` is an inline module in `lib.rs` for shared `Display` helpers (`join` writes any `&[T: Display]` comma-separated; `join_pairs` writes `key: value` pairs from any iterator of `(&K, &V)`, so both `Vec<(Expression, Expression)>` and `HashMap` use it). Public entry points (`eval`, `parse_program`, `repl::run`) have doc comments with an `# Errors` section.

## After the book

Deferred on purpose; don't push these before the book is done. Add new ideas here.

- **Evaluator:** division by zero and integer overflow (`+ - * /`, unary `-`) panic → `EvalError`s via `checked_*`. Distinguish "no value" from `null` (see the `Object::Null` decision). Deep or infinite recursion (`let f = fn() { f() }; f()`) overflows the stack and aborts the REPL → recursion depth limit with an `EvalError`.
- **Parser errors:** positions/spans (line, column); dedicated errors for unclosed delimiters, stray `)`, and `Token::Illegal` ("unexpected character"); follow-on errors after recovery inside blocks; `i64::MIN` can't be written as a literal; decide on stricter semicolons and trailing commas; an unterminated string's error message contains the rest of the input; shorten it once positions exist.
- **AST:** pretty printer (`{:#}`).
- **Tests:** regressions (`if !x)`, `fn(x,)`, `(@ + 1)`, too-large integers); a REPL test with input/output; lexer edge cases (Unicode).
- **Tooling:** `rustyline` for the REPL; individual `clippy::pedantic` lints if wanted (try one with `cargo clippy --all-targets -- -W clippy::<lint>`, keep it via `[lints.clippy]` in `Cargo.toml`). Already applied once, not enabled: `unnecessary_wraps`, `needless_pass_by_value`.
- **Memory:** closures stored in the environment that captured it form `Rc` cycles and leak (the book's Go relies on GC). Fine for a REPL; fix with `Weak` or a different design if ever needed.
- **Small fix:** the lexer test's `use Token::*` shadows the `Fn` trait (harmless for now).

## Progress

<!-- Update as chapters are completed. -->
- [x] 1 Lexing
- [x] 2 Parsing
- [x] 3 Evaluation
- [x] 4 Extending the interpreter
- [ ] 5 Macro system (lost chapter, optional)
