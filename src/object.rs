use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

use crate::ast::{Block, Expression};
use crate::display;
use crate::environment::Env;

#[derive(Debug)]
pub struct Function {
    pub parameters: Vec<String>,
    pub body: Block,
    pub env: Env,
}

// Not derived: functions compare by identity, so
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
    Puts,
}

impl Builtin {
    pub fn lookup(name: &str) -> Option<Self> {
        match name {
            "len" => Some(Self::Len),
            "first" => Some(Self::First),
            "last" => Some(Self::Last),
            "rest" => Some(Self::Rest),
            "push" => Some(Self::Push),
            "puts" => Some(Self::Puts),
            _ => None,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Len => "len",
            Self::First => "first",
            Self::Last => "last",
            Self::Rest => "rest",
            Self::Push => "push",
            Self::Puts => "puts",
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

    fn try_from(object: Object) -> Result<Self, Self::Error> {
        match object {
            Object::Integer(number) => Ok(Self::Integer(number)),
            Object::Boolean(boolean) => Ok(Self::Boolean(boolean)),
            Object::Str(text) => Ok(Self::Str(text)),
            _ => Err(object),
        }
    }
}

impl From<HashKey> for Expression {
    fn from(key: HashKey) -> Self {
        match key {
            HashKey::Integer(number) => Self::Integer(number),
            HashKey::Boolean(boolean) => Self::Boolean(boolean),
            HashKey::Str(text) => Self::Str(text),
        }
    }
}

impl fmt::Display for HashKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Integer(number) => write!(f, "{number}"),
            Self::Boolean(boolean) => write!(f, "{boolean}"),
            Self::Str(text) => write!(f, "\"{text}\""),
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
    Quote(Expression),
    Macro(Rc<Function>),
}

impl Object {
    pub fn is_truthy(&self) -> bool {
        match self {
            Object::Boolean(boolean) => *boolean,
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
            Object::Quote(_) => "quote",
            Object::Macro(_) => "macro",
        }
    }
}

impl TryFrom<Object> for Expression {
    type Error = Object;

    fn try_from(object: Object) -> Result<Self, Self::Error> {
        match object {
            Object::Integer(number) => Ok(Self::Integer(number)),
            Object::Boolean(boolean) => Ok(Self::Boolean(boolean)),
            Object::Str(text) => Ok(Self::Str(text)),
            Object::Null | Object::Function(_) | Object::Builtin(_) | Object::Macro(_) => {
                Err(object)
            }
            Object::Array(array) => {
                let array = array
                    .into_iter()
                    .map(Self::try_from)
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(Self::Array(array))
            }
            Object::Hash(map) => {
                let pairs = map
                    .into_iter()
                    .map(|(key, value)| {
                        let key = Self::from(key);
                        let value = Self::try_from(value)?;
                        Ok((key, value))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(Self::Hash(pairs))
            }
            Object::Quote(expression) => Ok(expression),
        }
    }
}

impl fmt::Display for Object {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Object::Integer(number) => write!(f, "{number}"),
            Object::Boolean(boolean) => write!(f, "{boolean}"),
            Object::Str(text) => write!(f, "\"{text}\""),
            Object::Null => f.write_str("null"),
            Object::Function(function) => {
                write!(f, "fn({}) {{ ... }}", function.parameters.join(", "))
            }
            Object::Builtin(builtin) => write!(f, "builtin function {}", builtin.name()),
            Object::Array(array) => write!(f, "[{}]", display::join(array)),
            Object::Hash(map) => write!(f, "{{{}}}", display::join_pairs(map)),
            Object::Quote(expression) => write!(f, "QUOTE({expression})"),
            Object::Macro(function) => {
                write!(f, "macro({}) {{ ... }}", function.parameters.join(", "))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::environment;

    #[test]
    fn unquote() {
        let quoted = Expression::Identifier("x".to_string());
        let function = Object::Function(Rc::new(Function {
            parameters: vec![],
            body: Block { statements: vec![] },
            env: environment::new_shared(),
        }));
        let macro_object = Object::Macro(Rc::new(Function {
            parameters: vec![],
            body: Block { statements: vec![] },
            env: environment::new_shared(),
        }));
        let cases = [
            (Object::Integer(1), Ok(Expression::Integer(1))),
            (Object::Boolean(true), Ok(Expression::Boolean(true))),
            (
                Object::Str("a".to_string()),
                Ok(Expression::Str("a".to_string())),
            ),
            (
                Object::Array(vec![Object::Integer(1), Object::Boolean(true)]),
                Ok(Expression::Array(vec![
                    Expression::Integer(1),
                    Expression::Boolean(true),
                ])),
            ),
            (
                Object::Hash(HashMap::from([(
                    HashKey::Str("a".to_string()),
                    Object::Integer(1),
                )])),
                Ok(Expression::Hash(vec![(
                    Expression::Str("a".to_string()),
                    Expression::Integer(1),
                )])),
            ),
            (Object::Quote(quoted.clone()), Ok(quoted)),
            (Object::Null, Err(Object::Null)),
            (
                Object::Builtin(Builtin::Len),
                Err(Object::Builtin(Builtin::Len)),
            ),
            (function.clone(), Err(function)),
            (macro_object.clone(), Err(macro_object)),
            (
                Object::Array(vec![Object::Integer(1), Object::Null]),
                Err(Object::Null),
            ),
            (
                Object::Hash(HashMap::from([(HashKey::Integer(1), Object::Null)])),
                Err(Object::Null),
            ),
        ];
        for (object, expected) in cases {
            let input = object.to_string();
            assert_eq!(Expression::try_from(object), expected, "input: {input}");
        }
    }
}
