use super::*;

#[track_caller]
fn parse(input: &str) -> Vec<Statement> {
    match Parser::new(Lexer::new(input)).parse_program() {
        Ok(program) => program.statements,
        Err(errors) => panic!("input: {input}\nexpected no parse errors, got: {errors:?}"),
    }
}

#[track_caller]
fn parse_errors(input: &str) -> Vec<ParseError> {
    match Parser::new(Lexer::new(input)).parse_program() {
        Ok(program) => panic!("input: {input}\nexpected parse errors, got: {program:?}"),
        Err(errors) => errors,
    }
}

#[track_caller]
fn parse_expression(input: &str) -> Expression {
    match parse(input).as_slice() {
        [Statement::Expression(expression)] => expression.clone(),
        statements => panic!("input: {input}\nexpected one expression, got: {statements:?}"),
    }
}

#[track_caller]
fn assert_parses(cases: &[(&str, Expression)]) {
    for (input, expected) in cases {
        assert_eq!(&parse_expression(input), expected, "input: {input}");
    }
}

fn int(value: i64) -> Expression {
    Expression::Integer(value)
}

fn ident(name: &str) -> Expression {
    Expression::Identifier(name.to_string())
}

fn boolean(b: bool) -> Expression {
    Expression::Boolean(b)
}

fn string(s: &str) -> Expression {
    Expression::Str(s.to_string())
}

fn prefix(operator: PrefixOperator, operand: Expression) -> Expression {
    Expression::Prefix {
        operator,
        operand: Box::new(operand),
    }
}

fn infix(left: Expression, operator: InfixOperator, right: Expression) -> Expression {
    Expression::Infix {
        left: Box::new(left),
        operator,
        right: Box::new(right),
    }
}

fn function(parameters: &[&str], body: Vec<Statement>) -> Expression {
    Expression::Function {
        parameters: parameters.iter().map(ToString::to_string).collect(),
        body: block(body),
    }
}

fn hash(pairs: &[(Expression, Expression)]) -> Expression {
    Expression::Hash(pairs.to_vec())
}

fn block(statements: Vec<Statement>) -> Block {
    Block { statements }
}

fn let_stmt(name: &str, value: Expression) -> Statement {
    Statement::Let {
        name: name.to_string(),
        value,
    }
}

fn return_stmt(value: Expression) -> Statement {
    Statement::Return(value)
}

fn expr_stmt(value: Expression) -> Statement {
    Statement::Expression(value)
}

fn prefix_stmt(operator: PrefixOperator, operand: Expression) -> Statement {
    expr_stmt(prefix(operator, operand))
}

fn infix_stmt(left: Expression, operator: InfixOperator, right: Expression) -> Statement {
    expr_stmt(infix(left, operator, right))
}

fn if_stmt(alternative: Option<&str>) -> Statement {
    expr_stmt(Expression::If {
        condition: Box::new(infix(ident("x"), InfixOperator::Lt, ident("y"))),
        consequence: block(vec![expr_stmt(ident("x"))]),
        alternative: alternative.map(|s| block(vec![expr_stmt(ident(s))])),
    })
}

#[test]
fn let_statements() {
    let input = "let x = 5;
let y = true;
let foobar = y;";
    let statements = parse(input);
    let expected = [
        let_stmt("x", int(5)),
        let_stmt("y", boolean(true)),
        let_stmt("foobar", ident("y")),
    ];
    assert_eq!(statements, expected)
}

#[test]
fn return_statements() {
    let input = "return 5;
return 10;
return 993322;";
    let statements = parse(input);
    let expected = [
        return_stmt(int(5)),
        return_stmt(int(10)),
        return_stmt(int(993322)),
    ];
    assert_eq!(statements, expected)
}

#[test]
fn identifier_expressions() {
    assert_parses(&[("foobar;", ident("foobar"))]);
}

#[test]
fn integer_literal_expressions() {
    assert_parses(&[("5;", int(5))]);
}

#[test]
fn boolean_expressions() {
    let input = "true;
false;";
    let statements = parse(input);
    let expected = [expr_stmt(boolean(true)), expr_stmt(boolean(false))];
    assert_eq!(statements, expected);
}

#[test]
fn string_expressions() {
    assert_parses(&[(r#""hello world";"#, string("hello world"))]);
}

#[test]
fn if_expressions() {
    let input = "if (x < y) { x };
if (x < y) { x } else { y }";
    let statements = parse(input);
    let expected = [if_stmt(None), if_stmt(Some("y"))];
    assert_eq!(statements, expected);
}

#[test]
fn function_expressions() {
    assert_parses(&[(
        "fn(x, y) { x + y; }",
        function(
            &["x", "y"],
            vec![infix_stmt(ident("x"), InfixOperator::Add, ident("y"))],
        ),
    )]);
}

#[test]
fn function_parameters() {
    assert_parses(&[
        ("fn() {}", function(&[], vec![])),
        ("fn(x) {}", function(&["x"], vec![])),
        ("fn(x, y, z) {}", function(&["x", "y", "z"], vec![])),
    ]);
}

#[test]
fn call_expressions() {
    assert_parses(&[(
        "add(1, 2 * 3, 4 + 5);",
        Expression::Call {
            function: Box::new(ident("add")),
            arguments: vec![
                int(1),
                infix(int(2), InfixOperator::Mul, int(3)),
                infix(int(4), InfixOperator::Add, int(5)),
            ],
        },
    )]);
}

#[test]
fn prefix_expressions() {
    let input = "!5;
-15;
!true;
!false;";
    let statements = parse(input);
    let expected = [
        prefix_stmt(PrefixOperator::Not, int(5)),
        prefix_stmt(PrefixOperator::Neg, int(15)),
        prefix_stmt(PrefixOperator::Not, boolean(true)),
        prefix_stmt(PrefixOperator::Not, boolean(false)),
    ];
    assert_eq!(statements, expected);
}

#[test]
fn infix_expressions() {
    let input = "5 + 5;
5 - 5;
5 * 5;
5 / 5;
5 > 5;
5 < 5;
5 == 5;
5 != 5;
true == true;
true != false;
false == false;";
    let statements = parse(input);
    let expected = [
        infix_stmt(int(5), InfixOperator::Add, int(5)),
        infix_stmt(int(5), InfixOperator::Sub, int(5)),
        infix_stmt(int(5), InfixOperator::Mul, int(5)),
        infix_stmt(int(5), InfixOperator::Div, int(5)),
        infix_stmt(int(5), InfixOperator::Gt, int(5)),
        infix_stmt(int(5), InfixOperator::Lt, int(5)),
        infix_stmt(int(5), InfixOperator::Eq, int(5)),
        infix_stmt(int(5), InfixOperator::NotEq, int(5)),
        infix_stmt(boolean(true), InfixOperator::Eq, boolean(true)),
        infix_stmt(boolean(true), InfixOperator::NotEq, boolean(false)),
        infix_stmt(boolean(false), InfixOperator::Eq, boolean(false)),
    ];
    assert_eq!(statements, expected);
}

#[test]
fn array() {
    assert_parses(&[(
        "[1, 2 * 2, 3 + 3]",
        Expression::Array(vec![
            int(1),
            infix(int(2), InfixOperator::Mul, int(2)),
            infix(int(3), InfixOperator::Add, int(3)),
        ]),
    )]);
}

#[test]
fn hash_string_keys() {
    assert_parses(&[(
        r#"{"one": 1, "two": 2, "three": 3}"#,
        hash(&[
            (string("one"), int(1)),
            (string("two"), int(2)),
            (string("three"), int(3)),
        ]),
    )]);
}

#[test]
fn hash_empty() {
    assert_parses(&[("{}", hash(&[]))]);
}

#[test]
fn hash_expression_values() {
    assert_parses(&[(
        r#"{"one": 0 + 1, "two": 10 - 8, "three": 15 / 5}"#,
        hash(&[
            (string("one"), infix(int(0), InfixOperator::Add, int(1))),
            (string("two"), infix(int(10), InfixOperator::Sub, int(8))),
            (string("three"), infix(int(15), InfixOperator::Div, int(5))),
        ]),
    )]);
}

#[test]
fn index() {
    assert_parses(&[(
        "myArray[1 + 1]",
        Expression::Index {
            left: Box::new(ident("myArray")),
            index: Box::new(infix(int(1), InfixOperator::Add, int(1))),
        },
    )]);
}

#[test]
fn operator_precedence() {
    let cases = [
        ("-a * b", "((-a) * b)"),
        ("!-a", "(!(-a))"),
        ("a + b + c", "((a + b) + c)"),
        ("a + b - c", "((a + b) - c)"),
        ("a * b * c", "((a * b) * c)"),
        ("a * b / c", "((a * b) / c)"),
        ("a + b / c", "(a + (b / c))"),
        ("a + b * c + d / e - f", "(((a + (b * c)) + (d / e)) - f)"),
        ("3 + 4; -5 * 5", "(3 + 4)((-5) * 5)"),
        ("5 > 4 == 3 < 4", "((5 > 4) == (3 < 4))"),
        ("5 < 4 != 3 > 4", "((5 < 4) != (3 > 4))"),
        (
            "3 + 4 * 5 == 3 * 1 + 4 * 5",
            "((3 + (4 * 5)) == ((3 * 1) + (4 * 5)))",
        ),
        ("true", "true"),
        ("false", "false"),
        ("3 > 5 == false", "((3 > 5) == false)"),
        ("3 < 5 == true", "((3 < 5) == true)"),
        ("1 + (2 + 3) + 4", "((1 + (2 + 3)) + 4)"),
        ("(5 + 5) * 2", "((5 + 5) * 2)"),
        ("2 / (5 + 5)", "(2 / (5 + 5))"),
        ("-(5 + 5)", "(-(5 + 5))"),
        ("!(true == true)", "(!(true == true))"),
        ("a + add(b * c) + d", "((a + add((b * c))) + d)"),
        (
            "add(a, b, 1, 2 * 3, 4 + 5, add(6, 7 * 8))",
            "add(a, b, 1, (2 * 3), (4 + 5), add(6, (7 * 8)))",
        ),
        (
            "add(a + b + c * d / f + g)",
            "add((((a + b) + ((c * d) / f)) + g))",
        ),
        (
            "a * [1, 2, 3, 4][b * c] * d",
            "((a * ([1, 2, 3, 4][(b * c)])) * d)",
        ),
        (
            "add(a * b[2], b[1], 2 * [1, 2][1])",
            "add((a * (b[2])), (b[1]), (2 * ([1, 2][1])))",
        ),
        // Not in the book: strings display with quotes.
        (r#""a" + "b""#, r#"("a" + "b")"#),
        (r#"{"a": a}"#, r#"{"a": a}"#),
    ];
    for (input, expected) in cases {
        let output: String = parse(input).iter().map(ToString::to_string).collect();
        assert_eq!(output, expected, "input: {input}");
    }
}

// Not in the book: the book lexes `"foo` as a normal string.
#[test]
fn unterminated_string() {
    assert_eq!(
        parse_errors(r#""foo"#),
        [ParseError::UnterminatedString("foo".to_string())]
    );
}
