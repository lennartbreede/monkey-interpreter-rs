use std::fmt;

use crate::ast::Block;
use crate::environment::Env;

#[derive(Debug, PartialEq, Clone)]
pub enum Object {
    Integer(i64),
    Boolean(bool),
    Null,
    Function {
        parameters: Vec<String>,
        body: Block,
        env: Env,
    },
}

impl Object {
    pub fn is_truthy(&self) -> bool {
        match self {
            Object::Integer(_) => true,
            Object::Boolean(value) => *value,
            Object::Null => false,
            Object::Function { .. } => true,
        }
    }

    pub fn type_name(&self) -> &'static str {
        match self {
            Object::Integer(_) => "integer",
            Object::Boolean(_) => "boolean",
            Object::Null => "null",
            Object::Function { .. } => "function",
        }
    }
}

impl fmt::Display for Object {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Object::Integer(number) => write!(f, "{number}"),
            Object::Boolean(boolean) => write!(f, "{boolean}"),
            Object::Null => f.write_str("null"),
            Object::Function { parameters, .. } => {
                write!(f, "fn({}) {{ ... }}", parameters.join(", "))
            }
        }
    }
}
