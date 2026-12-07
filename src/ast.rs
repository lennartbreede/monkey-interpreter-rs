#[derive(Debug)]
pub enum Statement {
    Let { name: String, value: Expression },
    Return { value: Expression },
    Expression { value: Expression },
}

#[derive(Debug)]
pub enum Expression {
    Integer { value: i64 },
}

pub struct Program {
    pub statements: Vec<Statement>,
}
