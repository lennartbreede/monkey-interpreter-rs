use std::{panic, thread};

use super::*;
use crate::lexer::Lexer;
use crate::parser::Parser;

fn parse(input: &str) -> Program {
    Parser::new(Lexer::new(input))
        .parse_program()
        .expect("this program should parse without errors")
}

#[track_caller]
fn eval_ok(input: &str) -> Object {
    match eval(&parse(input), &environment::new_shared()) {
        Ok(Some(object)) => object,
        Ok(None) => panic!("input: {input}\nexpected a value, got nothing"),
        Err(error) => panic!("input: {input}\nexpected a value, got error: {error:?}"),
    }
}

#[track_caller]
fn eval_err(input: &str) -> EvalError {
    match eval(&parse(input), &environment::new_shared()) {
        Ok(object) => panic!("input: {input}\nexpected an error, got: {object:?}"),
        Err(error) => error,
    }
}

#[track_caller]
fn assert_evals(cases: &[(&str, Object)]) {
    for (input, expected) in cases {
        assert_eq!(&eval_ok(input), expected, "input: {input}");
    }
}

#[track_caller]
fn assert_eval_errors(cases: &[(&str, EvalError)]) {
    for (input, expected) in cases {
        assert_eq!(&eval_err(input), expected, "input: {input}");
    }
}

/// Like [`assert_evals`], but also checks programs that give no value.
#[track_caller]
fn assert_values(cases: &[(&str, Option<Object>)]) {
    for (input, expected) in cases {
        let value = eval(&parse(input), &environment::new_shared()).unwrap_or_else(|error| {
            panic!("input: {input}\nexpected a value, got error: {error:?}")
        });
        assert_eq!(&value, expected, "input: {input}");
    }
}

fn int(number: i64) -> Object {
    Object::Integer(number)
}

fn boolean(boolean: bool) -> Object {
    Object::Boolean(boolean)
}

fn string(text: &str) -> Object {
    Object::Str(text.to_string())
}

fn null() -> Object {
    Object::Null
}

fn array(values: &[Object]) -> Object {
    Object::Array(values.to_vec())
}

fn mismatched_types(left: Object, operator: InfixOperator, right: Object) -> EvalError {
    EvalError::MismatchedTypes {
        left,
        operator,
        right,
    }
}

fn unsupported_prefix_operator(operator: PrefixOperator, operand: Object) -> EvalError {
    EvalError::UnsupportedPrefixOperator { operator, operand }
}

fn unsupported_infix_operator(left: Object, operator: InfixOperator, right: Object) -> EvalError {
    EvalError::UnsupportedInfixOperator {
        left,
        operator,
        right,
    }
}

fn infix_overflow(left: i64, operator: InfixOperator, right: i64) -> EvalError {
    EvalError::InfixOverflow {
        left,
        operator,
        right,
    }
}

fn prefix_overflow(operator: PrefixOperator, operand: i64) -> EvalError {
    EvalError::PrefixOverflow { operator, operand }
}

fn wrong_argument_count(expected: usize, found: usize) -> EvalError {
    EvalError::WrongArgumentCount { expected, found }
}

fn unsupported_argument(builtin: Builtin, found: Object) -> EvalError {
    EvalError::UnsupportedArgument { builtin, found }
}

/// The quote of `input`, which must be a single expression.
#[track_caller]
fn quoted(input: &str) -> Object {
    match parse(input).statements.as_slice() {
        [Statement::Expression(expression)] => Object::Quote(expression.clone()),
        _ => panic!("input: {input}\nexpected a single expression"),
    }
}

#[test]
fn integer_arithmetic() {
    assert_evals(&[
        ("5", int(5)),
        ("-5", int(-5)),
        ("5 + 5 + 5 + 5 - 10", int(10)),
        ("2 * 2 * 2 * 2 * 2", int(32)),
        ("-50 + 100 + -50", int(0)),
        ("5 * 2 + 10", int(20)),
        ("5 + 2 * 10", int(25)),
        ("20 + 2 * -10", int(0)),
        ("50 / 2 * 2 + 10", int(60)),
        ("2 * (5 + 10)", int(30)),
        ("3 * 3 * 3 + 10", int(37)),
        ("3 * (3 * 3) + 10", int(37)),
        ("(5 + 10 * 2 + 15 / 3) * 2 + -10", int(50)),
        ("7 / 2", int(3)),
        ("-7 / 2", int(-3)),
        ("9223372036854775807", int(i64::MAX)),
        ("-9223372036854775807", int(-i64::MAX)),
        ("-9223372036854775807 - 1", int(i64::MIN)),
        ("9223372036854775807 - 1 + 1", int(i64::MAX)),
        ("4611686018427387903 * 2", int(i64::MAX - 1)),
        ("(-9223372036854775807 - 1) / 1", int(i64::MIN)),
        ("(-9223372036854775807 - 1) / 2", int(i64::MIN / 2)),
    ]);
    assert_eval_errors(&[
        ("1 / 0", EvalError::DivisionByZero(1)),
        ("0 / 0", EvalError::DivisionByZero(0)),
        ("1 / (2 - 2)", EvalError::DivisionByZero(1)),
        (
            "(-9223372036854775807 - 1) / 0",
            EvalError::DivisionByZero(i64::MIN),
        ),
        (
            "9223372036854775807 + 1",
            infix_overflow(i64::MAX, InfixOperator::Add, 1),
        ),
        (
            "-9223372036854775807 - 2",
            infix_overflow(-i64::MAX, InfixOperator::Sub, 2),
        ),
        (
            "9223372036854775807 * 2",
            infix_overflow(i64::MAX, InfixOperator::Mul, 2),
        ),
        (
            "-9223372036854775807 * 2",
            infix_overflow(-i64::MAX, InfixOperator::Mul, 2),
        ),
        (
            "(-9223372036854775807 - 1) / -1",
            infix_overflow(i64::MIN, InfixOperator::Div, -1),
        ),
        (
            "-(-9223372036854775807 - 1)",
            prefix_overflow(PrefixOperator::Neg, i64::MIN),
        ),
    ]);
}

#[test]
fn comparisons() {
    assert_evals(&[
        ("true", boolean(true)),
        ("false", boolean(false)),
        ("1 < 2", boolean(true)),
        ("1 > 2", boolean(false)),
        ("1 < 1", boolean(false)),
        ("1 > 1", boolean(false)),
        ("1 == 1", boolean(true)),
        ("1 != 1", boolean(false)),
        ("1 == 2", boolean(false)),
        ("1 != 2", boolean(true)),
        ("true == true", boolean(true)),
        ("false == false", boolean(true)),
        ("true == false", boolean(false)),
        ("true != false", boolean(true)),
        ("false != true", boolean(true)),
        ("(1 < 2) == true", boolean(true)),
        ("(1 < 2) == false", boolean(false)),
        ("(1 > 2) == true", boolean(false)),
        ("(1 > 2) == false", boolean(true)),
    ]);
}

#[test]
fn strings() {
    assert_evals(&[
        (r#""Hello World!""#, string("Hello World!")),
        (r#""Hello" + " " + "World!""#, string("Hello World!")),
    ]);
    assert_eval_errors(&[(
        r#""Hello" - "World""#,
        unsupported_infix_operator(string("Hello"), InfixOperator::Sub, string("World")),
    )]);
}

#[test]
fn prefix_operators() {
    assert_evals(&[
        ("!true", boolean(false)),
        ("!false", boolean(true)),
        ("!5", boolean(false)),
        ("!!true", boolean(true)),
        ("!!false", boolean(false)),
        ("!!5", boolean(true)),
    ]);
    assert_eval_errors(&[(
        "-true",
        unsupported_prefix_operator(PrefixOperator::Neg, boolean(true)),
    )]);
}

#[test]
fn conditionals() {
    assert_evals(&[
        ("if (true) { 10 }", int(10)),
        ("if (false) { 10 }", null()),
        ("if (1) { 10 }", int(10)),
        ("if (1 < 2) { 10 }", int(10)),
        ("if (1 > 2) { 10 }", null()),
        ("if (1 > 2) { 10 } else { 20 }", int(20)),
        ("if (1 < 2) { 10 } else { 20 }", int(10)),
    ]);
}

#[test]
fn return_statements() {
    assert_evals(&[
        ("return 10;", int(10)),
        ("return 10; 9;", int(10)),
        ("return 2 * 5; 9;", int(10)),
        ("9; return 2 * 5; 9;", int(10)),
        (
            "if (10 > 1) {
  if (10 > 1) {
    return 10;
  }
  return 1;
}",
            int(10),
        ),
    ]);
}

#[test]
fn let_statements() {
    assert_evals(&[
        ("let a = 5; a;", int(5)),
        ("let a = 5 * 5; a;", int(25)),
        ("let a = 5; let b = a; b;", int(5)),
        ("let a = 5; let b = a; let c = a + b + 5; c;", int(15)),
    ]);
    assert_eval_errors(&[("foobar", EvalError::UnknownIdentifier("foobar".to_string()))]);
}

#[test]
fn identifiers() {
    assert_evals(&[
        ("let foo1 = 1; foo1", int(1)),
        ("let x1 = 2; let x2 = 3; x1 * x2", int(6)),
        ("let add = fn(a1, a2) { a1 + a2 }; add(1, 2)", int(3)),
    ]);
    assert_eval_errors(&[("foo1", EvalError::UnknownIdentifier("foo1".to_string()))]);
}

#[test]
fn statement_values() {
    assert_values(&[
        ("", None),
        ("let x = 1;", None),
        ("5; let x = 1;", None),
        ("let x = 1; x", Some(int(1))),
        ("return 7; let x = 1;", Some(int(7))),
        (r#"{}["a"]"#, Some(null())),
        ("let f = fn() { let x = 1; }; f()", Some(null())),
        ("if (true) { let x = 1; }", Some(null())),
        ("if (false) { 1 } else { let x = 1; }", Some(null())),
    ]);
}

#[test]
fn functions() {
    let env = environment::new_shared();
    let Ok(Some(Object::Function(function))) = eval(&parse("fn(x) { x + 2; };"), &env) else {
        panic!("this program should evaluate to a function");
    };

    assert_eq!(function.parameters, ["x"]);
    assert_eq!(
        function.body,
        Block {
            statements: vec![Statement::Expression(Expression::Infix {
                left: Box::new(Expression::Identifier("x".to_string())),
                operator: InfixOperator::Add,
                right: Box::new(Expression::Integer(2)),
            })],
        }
    );
    assert!(
        Rc::ptr_eq(&function.env, &env),
        "the function should capture the environment it was created in"
    );
}

#[test]
fn equality() {
    assert_evals(&[
        // Strings and arrays compare by value.
        (r#""a" == "a""#, boolean(true)),
        (r#""a" == "b""#, boolean(false)),
        (r#""a" != "a""#, boolean(false)),
        (r#""a" != "b""#, boolean(true)),
        ("[1, 2, 3] == [1, 2, 3]", boolean(true)),
        ("[1, 2, 3] == [2, 3]", boolean(false)),
        ("[1, 2, 3] != [1, 2, 3]", boolean(false)),
        ("[1, 2, 3] != [2, 3]", boolean(true)),
        // Functions compare by identity: a function equals itself (and its
        // copies), but never another function, even an identical one.
        ("let a = fn() {}; a == a", boolean(true)),
        ("let a = fn() {}; let b = a; a == b", boolean(true)),
        ("let a = fn() {}; let b = fn() {}; a == b", boolean(false)),
        ("let a = fn() {}; let b = fn() {}; a != b", boolean(true)),
        ("fn() {} == fn() {}", boolean(false)),
        // Macros too.
        ("let m = macro() {}; m == m", boolean(true)),
        ("let m = macro() {}; let n = m; m == n", boolean(true)),
        ("macro() {} == macro() {}", boolean(false)),
        ("fn() {} == macro() {}", boolean(false)),
        // Values of different types are unequal instead of an error, so a
        // possibly-`null` value can be compared. Every other operator still
        // rejects mixed types (see `error_propagation`).
        ("1 == true", boolean(false)),
        ("1 != true", boolean(true)),
        (r#""1" == 1"#, boolean(false)),
        (r#"{"a": 1}["b"] == 1"#, boolean(false)),
        ("first([]) != 0", boolean(true)),
        ("len == fn(x) { x }", boolean(false)),
        ("[1] == {1: 1}", boolean(false)),
    ]);
}

#[test]
fn calls() {
    assert_evals(&[
        ("let identity = fn(x) { x; }; identity(5);", int(5)),
        ("let identity = fn(x) { return x; }; identity(5);", int(5)),
        ("let double = fn(x) { x * 2; }; double(5);", int(10)),
        ("let add = fn(x, y) { x + y; }; add(5, 5);", int(10)),
        (
            "let add = fn(x, y) { x + y; }; add(5 + 5, add(5, 5));",
            int(20),
        ),
        ("fn(x) { x; }(5)", int(5)),
        // Arguments are evaluated in the caller's environment, not the callee's.
        (
            "let f = fn(a) { a; }; let g = fn(b) { f(b); }; g(5);",
            int(5),
        ),
    ]);
    assert_eval_errors(&[
        ("fn(x) { x; }()", wrong_argument_count(1, 0)),
        ("fn(x) { x; }(42, 27)", wrong_argument_count(1, 2)),
        ("fn() { 42; }(27)", wrong_argument_count(0, 1)),
        ("fn(a, b) { a + b; }(42)", wrong_argument_count(2, 1)),
        (
            "fn(a, b) { a + b; }(42, 27, 351)",
            wrong_argument_count(2, 3),
        ),
    ]);
    // A macro is only called through macro expansion, never directly.
    // Macros compare by identity, so match on the variant instead.
    let result = eval_err("macro(x) { x }(1)");
    assert!(
        matches!(
            result,
            EvalError::ExpectedFunction {
                found: Object::Macro(_)
            }
        ),
        "got: {result:?}"
    );
}

#[test]
fn closures() {
    let input = "let newAdder = fn(x) {
  fn(y) { x + y };
};

let addTwo = newAdder(2);
addTwo(2);";
    assert_eq!(eval_ok(input), int(4));
}

/// Runs `test` on a thread with the REPL's stack size (see `main.rs`): a test
/// thread's default 2 MiB overflow after fewer than 100 Monkey calls in debug
/// builds, long before `MAX_DEPTH`. A failing assertion is passed on as is.
fn with_repl_stack(test: impl FnOnce() + Send + 'static) {
    let thread = thread::Builder::new()
        .stack_size(256 * 1024 * 1024)
        .spawn(test)
        .expect("the test thread should start");
    if let Err(payload) = thread.join() {
        panic::resume_unwind(payload);
    }
}

#[test]
fn call_depth() {
    with_repl_stack(|| {
        let count = "let count = fn(n) { if (n == 0) { 0 } else { 1 + count(n - 1) } };";
        // `count(n)` makes `n + 1` calls.
        let deepest = format!("{count} count({})", MAX_DEPTH - 1);
        let too_deep = format!("{count} count({MAX_DEPTH})");
        let fails_deep = "let f = fn(n) { if (n == 0) { 1 / 0 } else { f(n - 1) } }; f(500)";

        assert_evals(&[(deepest.as_str(), int(MAX_DEPTH as i64 - 1))]);
        assert_eval_errors(&[
            (too_deep.as_str(), EvalError::CallDepthExceeded),
            ("let f = fn() { f() }; f()", EvalError::CallDepthExceeded),
            (
                "let a = fn() { b() }; let b = fn() { a() }; a()",
                EvalError::CallDepthExceeded,
            ),
            (fails_deep, EvalError::DivisionByZero(1)),
        ]);

        // Every error above left through `?`, and each `DepthGuard` it passed
        // was dropped on the way out.
        assert_eq!(DEPTH.get(), 0);
        assert_evals(&[(deepest.as_str(), int(MAX_DEPTH as i64 - 1))]);
    });
}

#[test]
fn arrays() {
    assert_evals(&[("[1, 2 * 2, 3 + 3]", array(&[int(1), int(4), int(6)]))]);
}

// Strings display with quotes, so `1` and `"1"` differ.
#[test]
fn display() {
    let cases = [
        (r#""hello""#, r#""hello""#),
        (r#"[1, "1"]"#, r#"[1, "1"]"#),
        (r#"{"a": "b"}"#, r#"{"a": "b"}"#),
        ("if (false) { 1 }", "null"),
        ("fn(x, y) { x + y }", "fn(x, y) { ... }"),
        ("macro(x, y) { x + y }", "macro(x, y) { ... }"),
        ("len", "builtin function len"),
        ("quote(1 + 2)", "QUOTE((1 + 2))"),
    ];
    for (input, expected) in cases {
        assert_eq!(eval_ok(input).to_string(), expected, "input: {input}");
    }
}

#[test]
fn array_index() {
    assert_evals(&[
        ("[1, 2, 3][0]", int(1)),
        ("[1, 2, 3][2]", int(3)),
        ("let i = 0; [1][i];", int(1)),
        ("[1, 2, 3][1 + 1];", int(3)),
        ("let myArray = [1, 2, 3]; myArray[2];", int(3)),
        (
            "let myArray = [1, 2, 3]; myArray[0] + myArray[1] + myArray[2];",
            int(6),
        ),
        (
            "let myArray = [1, 2, 3]; let i = myArray[0]; myArray[i]",
            int(2),
        ),
    ]);
    assert_eval_errors(&[
        ("[1, 2, 3][3]", EvalError::IndexOutOfBounds(3)),
        ("[1, 2, 3][-1]", EvalError::IndexOutOfBounds(-1)),
        (
            "1[0]",
            EvalError::UnsupportedIndex {
                left: int(1),
                index: int(0),
            },
        ),
        (
            r#"[1]["a"]"#,
            EvalError::UnsupportedIndex {
                left: Object::Array(vec![int(1)]),
                index: string("a"),
            },
        ),
    ]);
}

#[test]
fn hashes() {
    let input = r#"
            let two = "two";
            {
                "one": 10 - 9,
                two: 1 + 1,
                "thr" + "ee": 6 / 2,
                4: 4,
                true: 5,
                false: 6
            }
        "#;
    let expected = Object::Hash(HashMap::from([
        (HashKey::Str("one".to_string()), int(1)),
        (HashKey::Str("two".to_string()), int(2)),
        (HashKey::Str("three".to_string()), int(3)),
        (HashKey::Integer(4), int(4)),
        (HashKey::Boolean(true), int(5)),
        (HashKey::Boolean(false), int(6)),
    ]));
    assert_eq!(eval_ok(input), expected);
}

#[test]
fn hash_index() {
    assert_evals(&[
        (r#"{"foo": 5}["foo"]"#, int(5)),
        (r#"{"foo": 5}["bar"]"#, null()),
        (r#"let key = "foo"; {"foo": 5}[key]"#, int(5)),
        (r#"{}["foo"]"#, null()),
        ("{5: 5}[5]", int(5)),
        ("{true: 5}[true]", int(5)),
    ]);

    // Functions compare by identity, so match on the variant instead.
    let result = eval_err(r#"{"name": "Monkey"}[fn(x) { x }];"#);
    assert!(
        matches!(result, EvalError::UnsupportedHashKey(Object::Function(_))),
        "got: {result:?}"
    );
}

#[test]
fn builtin_len() {
    assert_evals(&[
        (r#"len("")"#, int(0)),
        (r#"len("four")"#, int(4)),
        (r#"len("hello world")"#, int(11)),
        ("len([1, 2, 3])", int(3)),
        ("len([])", int(0)),
    ]);
    assert_eval_errors(&[
        (r"len(1)", unsupported_argument(Builtin::Len, int(1))),
        (r#"len("one", "two")"#, wrong_argument_count(1, 2)),
    ]);
}

#[test]
fn builtin_first() {
    assert_evals(&[("first([1, 2, 3])", int(1)), ("first([])", null())]);
    assert_eval_errors(&[("first(1)", unsupported_argument(Builtin::First, int(1)))]);
}

#[test]
fn builtin_last() {
    assert_evals(&[("last([1, 2, 3])", int(3)), ("last([])", null())]);
    assert_eval_errors(&[("last(1)", unsupported_argument(Builtin::Last, int(1)))]);
}

#[test]
fn builtin_rest() {
    assert_evals(&[
        ("rest([1, 2, 3])", array(&[int(2), int(3)])),
        ("rest([1])", array(&[])),
        ("rest([])", null()),
    ]);
}

#[test]
fn builtin_push() {
    assert_evals(&[("push([], 1)", array(&[int(1)]))]);
    assert_eval_errors(&[("push(1, 1)", unsupported_argument(Builtin::Push, int(1)))]);
}

#[test]
fn builtin_puts() {
    assert_evals(&[(r#"puts("hello", "world!")"#, null())]);
}

#[test]
fn quote() {
    assert_evals(&[
        ("quote(5)", quoted("5")),
        ("quote(5 + 8)", quoted("5 + 8")),
        ("quote(foobar)", quoted("foobar")),
        ("quote(foobar + barfoo)", quoted("foobar + barfoo")),
        ("let q = quote(1 + 2); q", quoted("1 + 2")),
        ("let quote = 5; quote(x)", quoted("x")),
    ]);
    assert_eval_errors(&[
        ("quote()", wrong_argument_count(1, 0)),
        ("quote(1, 2)", wrong_argument_count(1, 2)),
        (
            "let q = quote(1); q()",
            EvalError::ExpectedFunction { found: quoted("1") },
        ),
    ]);
}

#[test]
fn unquote() {
    assert_evals(&[
        ("quote(unquote(4))", quoted("4")),
        ("quote(unquote(4 + 4))", quoted("8")),
        ("quote(8 + unquote(4 + 4))", quoted("8 + 8")),
        ("quote(unquote(4 + 4) + 8)", quoted("8 + 8")),
        ("let foobar = 8; quote(foobar)", quoted("foobar")),
        ("let foobar = 8; quote(unquote(foobar))", quoted("8")),
        ("quote(unquote(true))", quoted("true")),
        ("quote(unquote(true == false))", quoted("false")),
        ("quote(unquote(quote(4 + 4)))", quoted("4 + 4")),
        (
            "let quotedInfixExpression = quote(4 + 4); \
             quote(unquote(4 + 4) + unquote(quotedInfixExpression))",
            quoted("8 + (4 + 4)"),
        ),
        (r#"quote(unquote("a"))"#, quoted(r#""a""#)),
        ("quote(unquote([1, 2]))", quoted("[1, 2]")),
        (r#"quote(unquote({"a": 1}))"#, quoted(r#"{"a": 1}"#)),
        ("quote(fn(x) { unquote(1 + 1) })", quoted("fn(x) { 2 }")),
    ]);
    assert_eval_errors(&[
        (
            "quote(unquote(len))",
            EvalError::UnsupportedUnquote(Object::Builtin(Builtin::Len)),
        ),
        (
            "quote(unquote(if (false) { 1 }))",
            EvalError::UnsupportedUnquote(null()),
        ),
        (
            "quote(unquote(x))",
            EvalError::UnknownIdentifier("x".to_string()),
        ),
        ("quote(unquote(1, 2))", wrong_argument_count(1, 2)),
        ("quote(unquote())", wrong_argument_count(1, 0)),
        (
            "unquote(1)",
            EvalError::UnknownIdentifier("unquote".to_string()),
        ),
    ]);
}

/// Defines the macros of `input` in a fresh macro environment and expands
/// the rest of the program.
fn expand(input: &str) -> Result<Program, EvalError> {
    let macro_env = environment::new_shared();
    let program = super::define_macros(parse(input), &macro_env);
    super::expand_macros(program, &macro_env)
}

#[track_caller]
fn assert_expands(cases: &[(&str, &str)]) {
    for &(input, expected) in cases {
        assert_eq!(expand(input), Ok(parse(expected)), "input: {input}");
    }
}

#[track_caller]
fn assert_expand_errors(cases: &[(&str, EvalError)]) {
    for (input, expected) in cases {
        assert_eq!(expand(input).as_ref(), Err(expected), "input: {input}");
    }
}

#[test]
fn define_macros() {
    let input = "
        let number = 1;
        let function = fn(x, y) { x + y };
        let mymacro = macro(x, y) { x + y; };
    ";
    let macro_env = environment::new_shared();
    let program = super::define_macros(parse(input), &macro_env);

    // Macro definitions are removed from the program, everything else stays.
    assert_eq!(
        program,
        parse("let number = 1; let function = fn(x, y) { x + y };")
    );

    // Only macros end up in the macro environment.
    assert_eq!(macro_env.borrow().get("number"), None);
    assert_eq!(macro_env.borrow().get("function"), None);
    let Some(Object::Macro(function)) = macro_env.borrow().get("mymacro") else {
        panic!("`mymacro` should be defined as a macro");
    };
    assert_eq!(function.parameters, ["x", "y"]);
    assert_eq!(function.body, parse("x + y;"));

    // Only top-level `let`s define macros.
    let input = "let f = fn() { let inner = macro() { quote(1) }; };";
    let macro_env = environment::new_shared();
    let program = super::define_macros(parse(input), &macro_env);
    assert_eq!(program, parse(input));
    assert_eq!(macro_env.borrow().get("inner"), None);

    // Only `let`s define macros: a bare macro literal stays in the program.
    let input = "macro(x) { x };";
    let macro_env = environment::new_shared();
    let program = super::define_macros(parse(input), &macro_env);
    assert_eq!(program, parse(input));
}

#[test]
fn expand_macros() {
    assert_expands(&[
        (
            "let infixExpression = macro() { quote(1 + 2); }; infixExpression();",
            "(1 + 2)",
        ),
        (
            "let reverse = macro(a, b) { quote(unquote(b) - unquote(a)); }; \
             reverse(2 + 2, 10 - 5);",
            "(10 - 5) - (2 + 2)",
        ),
        (
            r#"
            let unless = macro(condition, consequence, alternative) {
                quote(if (!(unquote(condition))) {
                    unquote(consequence);
                } else {
                    unquote(alternative);
                });
            };
            unless(10 > 5, puts("not greater"), puts("greater"));
            "#,
            r#"if (!(10 > 5)) { puts("not greater") } else { puts("greater") }"#,
        ),
        // Arguments are passed as code, never evaluated.
        ("let m = macro(x) { quote(1) }; m(foobar)", "1"),
        // Macro calls are expanded anywhere in the program.
        ("let m = macro() { quote(1) }; fn() { m() }", "fn() { 1 }"),
        ("let m = macro() { quote(1) }; [m(), m()]", "[1, 1]"),
        // All macros are defined before any is expanded.
        ("m(); let m = macro() { quote(1) };", "1"),
        // Calls of anything else stay as they are.
        (
            "let m = macro() { quote(1) }; let f = fn() { 2 }; f()",
            "let f = fn() { 2 }; f()",
        ),
    ]);
    assert_expand_errors(&[
        (
            "let m = macro() { 1 }; m()",
            EvalError::ExpectedQuote { found: int(1) },
        ),
        (
            "let m = macro(x) { quote(1) }; m()",
            wrong_argument_count(1, 0),
        ),
        (
            "let m = macro() { quote(unquote(foobar)) }; m()",
            EvalError::UnknownIdentifier("foobar".to_string()),
        ),
    ]);
}

#[test]
fn higher_order_functions() {
    let map = "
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
        ";
    let reduce = "
            let reduce = fn(arr, initial, f) {
                let iter = fn(arr, result) {
                    if (len(arr) == 0) {
                        result
                    } else {
                        iter(rest(arr), f(result, first(arr)));
                    }
                };
                iter(arr, initial);
            };
            let sum = fn(arr) {
                reduce(arr, 0, fn(initial, el) { initial + el });
            };
        ";
    let cases = [
        (
            format!("{map} let double = fn(x) {{ x * 2 }}; map([1, 2, 3, 4], double);"),
            array(&[int(2), int(4), int(6), int(8)]),
        ),
        (format!("{reduce} sum([1, 2, 3, 4, 5]);"), int(15)),
    ];
    for (input, expected) in cases {
        assert_eq!(eval_ok(&input), expected, "input: {input}");
    }
}

#[test]
fn error_propagation() {
    assert_eval_errors(&[
        (
            "5 + true;",
            mismatched_types(int(5), InfixOperator::Add, boolean(true)),
        ),
        (
            "5 + true; 5;",
            mismatched_types(int(5), InfixOperator::Add, boolean(true)),
        ),
        (
            "true + false;",
            unsupported_infix_operator(boolean(true), InfixOperator::Add, boolean(false)),
        ),
        (
            "5; true + false; 5",
            unsupported_infix_operator(boolean(true), InfixOperator::Add, boolean(false)),
        ),
        (
            "if (10 > 1) { true + false; }",
            unsupported_infix_operator(boolean(true), InfixOperator::Add, boolean(false)),
        ),
        (
            "if (10 > 1) {
  if (10 > 1) {
    return true + false;
  }
  return 1;
}",
            unsupported_infix_operator(boolean(true), InfixOperator::Add, boolean(false)),
        ),
    ]);
}
