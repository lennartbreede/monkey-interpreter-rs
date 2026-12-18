use super::*;

fn parse(input: &str) -> Program {
    let lexer = Lexer::new(input);
    let mut parser = Parser::new(lexer);
    parser
        .parse_program()
        .expect("this program should parse without errors")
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

fn function(parameters: Vec<String>, body: Block) -> Expression {
    Expression::Function { parameters, body }
}

fn block(statements: Vec<Statement>) -> Block {
    Block { statements }
}

fn empty_block() -> Block {
    block(Vec::new())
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

fn function_stmt(parameters: &[&str], body: Block) -> Statement {
    expr_stmt(function(
        parameters.iter().map(|s| s.to_string()).collect(),
        body,
    ))
}

fn array_stmt(expressions: &[Expression]) -> Statement {
    expr_stmt(Expression::Array(expressions.to_vec()))
}

fn hash_stmt(pairs: &[(Expression, Expression)]) -> Statement {
    expr_stmt(Expression::Hash(pairs.to_vec()))
}

#[test]
fn let_statements() {
    let input = "let x = 5;
let y = true;
let foobar = y;";
    let program = parse(input);
    let expected = [
        let_stmt("x", int(5)),
        let_stmt("y", boolean(true)),
        let_stmt("foobar", ident("y")),
    ];
    assert_eq!(program.statements, expected)
}

#[test]
fn return_statements() {
    let input = "return 5;
return 10;
return 993322;";
    let program = parse(input);
    let expected = [
        return_stmt(int(5)),
        return_stmt(int(10)),
        return_stmt(int(993322)),
    ];
    assert_eq!(program.statements, expected)
}

#[test]
fn identifier_expressions() {
    let input = "foobar;";
    let program = parse(input);
    let expected = [expr_stmt(ident("foobar"))];
    assert_eq!(program.statements, expected);
}

#[test]
fn integer_literal_expressions() {
    let input = "5;";
    let program = parse(input);
    let expected = [expr_stmt(int(5))];
    assert_eq!(program.statements, expected);
}

#[test]
fn boolean_expressions() {
    let input = "true;
false;";
    let program = parse(input);
    let expected = [expr_stmt(boolean(true)), expr_stmt(boolean(false))];
    assert_eq!(program.statements, expected);
}

#[test]
fn string_expressions() {
    let input = r#""hello world";"#;
    let program = parse(input);
    let expected = [expr_stmt(string("hello world"))];
    assert_eq!(program.statements, expected);
}

#[test]
fn if_expressions() {
    let input = "if (x < y) { x };
if (x < y) { x } else { y }";
    let program = parse(input);
    let expected = [if_stmt(None), if_stmt(Some("y"))];
    assert_eq!(program.statements, expected);
}

#[test]
fn function_expressions() {
    let program = parse("fn(x, y) { x + y; }");
    let expected = [function_stmt(
        &["x", "y"],
        block(vec![infix_stmt(ident("x"), InfixOperator::Add, ident("y"))]),
    )];
    assert_eq!(program.statements, expected);
}

#[test]
fn function_parameters() {
    let cases = [
        ("fn() {}", vec![function_stmt(&[], empty_block())]),
        ("fn(x) {}", vec![function_stmt(&["x"], empty_block())]),
        (
            "fn(x, y, z) {}",
            vec![function_stmt(&["x", "y", "z"], empty_block())],
        ),
    ];
    for (input, expected) in cases {
        let program = parse(input);
        assert_eq!(program.statements, expected);
    }
}

#[test]
fn call_expressions() {
    let input = "add(1, 2 * 3, 4 + 5);";
    let program = parse(input);
    let expected = [expr_stmt(Expression::Call {
        function: Box::new(ident("add")),
        arguments: vec![
            int(1),
            infix(int(2), InfixOperator::Mul, int(3)),
            infix(int(4), InfixOperator::Add, int(5)),
        ],
    })];
    assert_eq!(program.statements, expected);
}

#[test]
fn prefix_expressions() {
    let input = "!5;
-15;
!true;
!false;";
    let program = parse(input);
    let expected = [
        prefix_stmt(PrefixOperator::Not, int(5)),
        prefix_stmt(PrefixOperator::Neg, int(15)),
        prefix_stmt(PrefixOperator::Not, boolean(true)),
        prefix_stmt(PrefixOperator::Not, boolean(false)),
    ];
    assert_eq!(program.statements, expected);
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
    let program = parse(input);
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
    assert_eq!(program.statements, expected);
}

#[test]
fn array() {
    let input = "[1, 2 * 2, 3 + 3]";
    let program = parse(input);
    let expected = [array_stmt(&[
        int(1),
        infix(int(2), InfixOperator::Mul, int(2)),
        infix(int(3), InfixOperator::Add, int(3)),
    ])];
    assert_eq!(program.statements, expected);
}

#[test]
fn hash_string_keys() {
    let input = r#"{"one": 1, "two": 2, "three": 3}"#;
    let program = parse(input);
    let expected = [hash_stmt(&[
        (string("one"), int(1)),
        (string("two"), int(2)),
        (string("three"), int(3)),
    ])];
    assert_eq!(program.statements, expected);
}

#[test]
fn hash_empty() {
    let program = parse("{}");
    assert_eq!(program.statements, [hash_stmt(&[])]);
}

#[test]
fn hash_expression_values() {
    let input = r#"{"one": 0 + 1, "two": 10 - 8, "three": 15 / 5}"#;
    let program = parse(input);
    let expected = [hash_stmt(&[
        (string("one"), infix(int(0), InfixOperator::Add, int(1))),
        (string("two"), infix(int(10), InfixOperator::Sub, int(8))),
        (string("three"), infix(int(15), InfixOperator::Div, int(5))),
    ])];
    assert_eq!(program.statements, expected);
}

#[test]
fn index() {
    let input = "myArray[1 + 1]";
    let program = parse(input);
    let expected = [expr_stmt(Expression::Index {
        left: Box::new(ident("myArray")),
        index: Box::new(infix(int(1), InfixOperator::Add, int(1))),
    })];
    assert_eq!(program.statements, expected);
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
        let program = parse(input);
        assert_eq!(program.to_string(), expected, "input: {input}");
    }
}

// Not in the book: the book lexes `"foo` as a normal string.
#[test]
fn unterminated_string() {
    let input = r#""foo"#;
    let lexer = Lexer::new(input);
    let mut parser = Parser::new(lexer);
    assert_eq!(
        parser.parse_program(),
        Err(vec![ParseError::UnterminatedString("foo".to_string())])
    );
}
