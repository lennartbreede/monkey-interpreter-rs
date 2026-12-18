use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

use crate::ast::Block;
use crate::display;
use crate::environment::Env;

#[derive(Debug)]
pub struct Function {
    pub parameters: Vec<String>,
    pub body: Block,
    pub env: Env,
}

// Not derived: functions compare by identity, like in the book, so
// `let a = fn() {}; a == a` is true but two separately created functions
// are never equal, even with the same parameters and body. This only
// works because a `Function` always lives behind an `Rc`: cloning an
// `Object::Function` (as every `Environment::get` does) copies the pointer,
// not the function, so all copies share one address. `Function` therefore
// doesn't implement `Clone`.
impl PartialEq for Function {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Builtin {
    Len,
    First,
    Last,
    Rest,
    Push,
}

impl Builtin {
    pub fn lookup(name: &str) -> Option<Self> {
        match name {
            "len" => Some(Builtin::Len),
            "first" => Some(Builtin::First),
            "last" => Some(Builtin::Last),
            "rest" => Some(Builtin::Rest),
            "push" => Some(Builtin::Push),
            _ => None,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Builtin::Len => "len",
            Builtin::First => "first",
            Builtin::Last => "last",
            Builtin::Rest => "rest",
            Builtin::Push => "push",
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub enum HashKey {
    Integer(i64),
    Boolean(bool),
    Str(String),
}

impl TryFrom<Object> for HashKey {
    type Error = Object;

    fn try_from(value: Object) -> Result<Self, Self::Error> {
        match value {
            Object::Integer(number) => Ok(Self::Integer(number)),
            Object::Boolean(boolean) => Ok(Self::Boolean(boolean)),
            Object::Str(text) => Ok(Self::Str(text)),
            _ => Err(value),
        }
    }
}

impl fmt::Display for HashKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Integer(number) => write!(f, "{number}"),
            Self::Boolean(boolean) => write!(f, "{boolean}"),
            Self::Str(string) => write!(f, "\"{string}\""),
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum Object {
    Integer(i64),
    Boolean(bool),
    Str(String),
    Null,
    Function(Rc<Function>),
    Builtin(Builtin),
    Array(Vec<Object>),
    Hash(HashMap<HashKey, Object>),
}

impl Object {
    pub fn is_truthy(&self) -> bool {
        match self {
            Object::Boolean(value) => *value,
            Object::Null => false,
            _ => true,
        }
    }

    pub fn type_name(&self) -> &'static str {
        match self {
            Object::Integer(_) => "integer",
            Object::Boolean(_) => "boolean",
            Object::Str(_) => "string",
            Object::Null => "null",
            Object::Function(_) => "function",
            Object::Builtin(_) => "builtin",
            Object::Array(_) => "array",
            Object::Hash(_) => "hash",
        }
    }
}

impl fmt::Display for Object {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Object::Integer(number) => write!(f, "{number}"),
            Object::Boolean(boolean) => write!(f, "{boolean}"),
            Object::Str(string) => write!(f, "{string}"),
            Object::Null => f.write_str("null"),
            Object::Function(function) => {
                write!(f, "fn({}) {{ ... }}", function.parameters.join(", "))
            }
            Object::Builtin(builtin) => write!(f, "builtin function {}", builtin.name()),
            Object::Array(array) => {
                write!(f, "[{}]", display::join(array))
            }
            Object::Hash(map) => {
                let strings = map
                    .iter()
                    .map(|(key, value)| format!("{key}: {value}"))
                    .collect::<Vec<_>>();
                write!(f, "{{{}}}", display::join(&strings))
            }
        }
    }
}
