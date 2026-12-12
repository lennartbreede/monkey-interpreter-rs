use std::fmt;

#[derive(Debug, PartialEq, Clone)]
pub enum Object {
    Integer(i64),
    Boolean(bool),
    Null,
}

impl Object {
    pub fn is_truthy(&self) -> bool {
        match self {
            Object::Integer(_) => true,
            Object::Boolean(value) => *value,
            Object::Null => false,
        }
    }

    pub fn type_name(&self) -> &'static str {
        match self {
            Object::Integer(_) => "integer",
            Object::Boolean(_) => "boolean",
            Object::Null => "null",
        }
    }
}

impl fmt::Display for Object {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Object::Integer(number) => write!(f, "{number}"),
            Object::Boolean(boolean) => write!(f, "{boolean}"),
            Object::Null => f.write_str("null"),
        }
    }
}
