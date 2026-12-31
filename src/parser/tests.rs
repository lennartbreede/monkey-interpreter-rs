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
fn assert_parse_errors(cases: &[(&str, Vec<ParseError>)]) {
    for (input, expected) in cases {
        assert_eq!(&parse_errors(input), expected, "input: {input}");
    }
}

#[track_caller]
fn parse_statement(input: &str) -> Statement {
    match parse(input).as_slice() {
        [statement] => statement.clone(),
        statements => panic!("input: {input}\nexpected one statement, got: {statements:?}"),
    }
}

#[track_caller]
fn parse_expression(input: &str) -> Expression {
    match parse_statement(input) {
        Statement::Expression(expression) => expression,
        statement => panic!("input: {input}\nexpected an expression, got: {statement:?}"),
    }
}

#[track_caller]
fn assert_parses(cases: &[(&str, Expression)]) {
    for (input, expected) in cases {
        assert_eq!(&parse_expression(input), expected, "input: {input}");
    }
}

#[track_caller]
fn assert_parses_statements(cases: &[(&str, Statement)]) {
    for (input, expected) in cases {
        assert_eq!(&parse_statement(input), expected, "input: {input}");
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

fn macro_literal(parameters: &[&str], body: Vec<Statement>) -> Expression {
    Expression::Macro {
        parameters: parameters.iter().map(ToString::to_string).collect(),
        body: block(body),
    }
}

fn array(items: &[Expression]) -> Expression {
    Expression::Array(items.to_vec())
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

#[test]
fn let_statements() {
    assert_parses_statements(&[
        ("let x = 5;", let_stmt("x", int(5))),
        ("let y = true;", let_stmt("y", boolean(true))),
        ("let foobar = y;", let_stmt("foobar", ident("y"))),
    ]);
}

#[test]
fn identifiers() {
    assert_parses(&[
        ("foo1", ident("foo1")),
        (
            "a1 + b2",
            infix(ident("a1"), InfixOperator::Add, ident("b2")),
        ),
    ]);
    assert_parses_statements(&[("let foo1 = 1;", let_stmt("foo1", int(1)))]);
}

#[test]
fn return_statements() {
    assert_parses_statements(&[
        ("return 5;", return_stmt(int(5))),
        ("return 10;", return_stmt(int(10))),
        ("return 993322;", return_stmt(int(993322))),
    ]);
}

#[test]
fn literals() {
    assert_parses(&[
        ("foobar;", ident("foobar")),
        ("5;", int(5)),
        ("true;", boolean(true)),
        ("false;", boolean(false)),
        (r#""hello world";"#, string("hello world")),
    ]);
}

#[test]
fn prefix_operators() {
    assert_parses(&[
        ("!5;", prefix(PrefixOperator::Not, int(5))),
        ("-15;", prefix(PrefixOperator::Neg, int(15))),
        ("!true;", prefix(PrefixOperator::Not, boolean(true))),
        ("!false;", prefix(PrefixOperator::Not, boolean(false))),
    ]);
}

#[test]
fn infix_operators() {
    assert_parses(&[
        ("5 + 5;", infix(int(5), InfixOperator::Add, int(5))),
        ("5 - 5;", infix(int(5), InfixOperator::Sub, int(5))),
        ("5 * 5;", infix(int(5), InfixOperator::Mul, int(5))),
        ("5 / 5;", infix(int(5), InfixOperator::Div, int(5))),
        ("5 > 5;", infix(int(5), InfixOperator::Gt, int(5))),
        ("5 < 5;", infix(int(5), InfixOperator::Lt, int(5))),
        ("5 == 5;", infix(int(5), InfixOperator::Eq, int(5))),
        ("5 != 5;", infix(int(5), InfixOperator::NotEq, int(5))),
        (
            "true == true;",
            infix(boolean(true), InfixOperator::Eq, boolean(true)),
        ),
        (
            "true != false;",
            infix(boolean(true), InfixOperator::NotEq, boolean(false)),
        ),
        (
            "false == false;",
            infix(boolean(false), InfixOperator::Eq, boolean(false)),
        ),
    ]);
}

#[test]
fn conditionals() {
    let condition = || Box::new(infix(ident("x"), InfixOperator::Lt, ident("y")));
    assert_parses(&[
        (
            "if (x < y) { x };",
            Expression::If {
                condition: condition(),
                consequence: block(vec![expr_stmt(ident("x"))]),
                alternative: None,
            },
        ),
        (
            "if (x < y) { x } else { y }",
            Expression::If {
                condition: condition(),
                consequence: block(vec![expr_stmt(ident("x"))]),
                alternative: Some(block(vec![expr_stmt(ident("y"))])),
            },
        ),
    ]);
}

#[test]
fn functions() {
    assert_parses(&[
        (
            "fn(x, y) { x + y; }",
            function(
                &["x", "y"],
                vec![expr_stmt(infix(ident("x"), InfixOperator::Add, ident("y")))],
            ),
        ),
        ("fn() {}", function(&[], vec![])),
        ("fn(x) {}", function(&["x"], vec![])),
        ("fn(x, y, z) {}", function(&["x", "y", "z"], vec![])),
    ]);
}

#[test]
fn macros() {
    assert_parses(&[
        (
            "macro(x, y) { x + y; }",
            macro_literal(
                &["x", "y"],
                vec![expr_stmt(infix(ident("x"), InfixOperator::Add, ident("y")))],
            ),
        ),
        ("macro() {}", macro_literal(&[], vec![])),
        ("macro(x) {}", macro_literal(&["x"], vec![])),
    ]);
    assert_parse_errors(&[(
        "macro x {}",
        vec![ParseError::ExpectedToken {
            expected: Token::LParen,
            found: Token::Ident("x".to_string()),
        }],
    )]);
}

#[test]
fn calls() {
    assert_parses(&[
        (
            "add(1, 2 * 3, 4 + 5);",
            Expression::Call {
                function: Box::new(ident("add")),
                arguments: vec![
                    int(1),
                    infix(int(2), InfixOperator::Mul, int(3)),
                    infix(int(4), InfixOperator::Add, int(5)),
                ],
            },
        ),
        (
            "add()",
            Expression::Call {
                function: Box::new(ident("add")),
                arguments: vec![],
            },
        ),
    ]);
}

#[test]
fn arrays() {
    assert_parses(&[(
        "[1, 2 * 2, 3 + 3]",
        array(&[
            int(1),
            infix(int(2), InfixOperator::Mul, int(2)),
            infix(int(3), InfixOperator::Add, int(3)),
        ]),
    )]);
}

#[test]
fn array_index() {
    assert_parses(&[(
        "myArray[1 + 1]",
        Expression::Index {
            left: Box::new(ident("myArray")),
            index: Box::new(infix(int(1), InfixOperator::Add, int(1))),
        },
    )]);
}

#[test]
fn hashes() {
    assert_parses(&[
        (
            r#"{"one": 1, "two": 2, "three": 3}"#,
            hash(&[
                (string("one"), int(1)),
                (string("two"), int(2)),
                (string("three"), int(3)),
            ]),
        ),
        ("{}", hash(&[])),
        (
            r#"{"one": 0 + 1, "two": 10 - 8, "three": 15 / 5}"#,
            hash(&[
                (string("one"), infix(int(0), InfixOperator::Add, int(1))),
                (string("two"), infix(int(10), InfixOperator::Sub, int(8))),
                (string("three"), infix(int(15), InfixOperator::Div, int(5))),
            ]),
        ),
    ]);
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
    ];
    for (input, expected) in cases {
        let output: String = parse(input).iter().map(ToString::to_string).collect();
        assert_eq!(output, expected, "input: {input}");
    }
}

#[test]
fn unterminated_string() {
    assert_eq!(
        parse_errors(r#""foo"#),
        [ParseError::UnterminatedString("foo".to_string())]
    );
}

#[test]
fn syntax_errors() {
    assert_parse_errors(&[
        (
            "let = 5;",
            vec![ParseError::ExpectedIdentifier {
                found: Token::Assign,
            }],
        ),
        (
            "let x 5;",
            vec![ParseError::ExpectedToken {
                expected: Token::Assign,
                found: Token::Int("5".to_string()),
            }],
        ),
        (
            ")",
            vec![ParseError::ExpectedExpression {
                found: Token::RParen,
            }],
        ),
        (
            "@",
            vec![ParseError::ExpectedExpression {
                found: Token::Illegal('@'),
            }],
        ),
        (
            "add(1 2)",
            vec![ParseError::ExpectedCommaOrClose {
                close: Token::RParen,
                found: Token::Int("2".to_string()),
            }],
        ),
        (
            "[1 2]",
            vec![ParseError::ExpectedCommaOrClose {
                close: Token::RBracket,
                found: Token::Int("2".to_string()),
            }],
        ),
        (
            "99999999999999999999",
            vec![ParseError::IntegerTooLarge(
                "99999999999999999999".to_string(),
            )],
        ),
        // After an error, parsing continues with the next statement.
        (
            "let = 1; let y = ;",
            vec![
                ParseError::ExpectedIdentifier {
                    found: Token::Assign,
                },
                ParseError::ExpectedExpression {
                    found: Token::Semicolon,
                },
            ],
        ),
    ]);
}
