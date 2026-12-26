use super::EvalError;
use crate::object::{Builtin, Object};

pub(super) fn apply(builtin: Builtin, arguments: &[Object]) -> Result<Object, EvalError> {
    match builtin {
        Builtin::Len => len(arguments),
        Builtin::First => first(arguments),
        Builtin::Last => last(arguments),
        Builtin::Rest => rest(arguments),
        Builtin::Push => push(arguments),
        Builtin::Puts => Ok(puts(arguments)),
    }
}

fn len(arguments: &[Object]) -> Result<Object, EvalError> {
    match arguments {
        [Object::Str(text)] => Ok(Object::Integer(text.chars().count() as i64)),
        [Object::Array(array)] => Ok(Object::Integer(array.len() as i64)),
        [other] => Err(unsupported(Builtin::Len, other)),
        _ => Err(wrong_count(1, arguments)),
    }
}

fn first(arguments: &[Object]) -> Result<Object, EvalError> {
    match arguments {
        [Object::Array(array)] => Ok(array.first().cloned().unwrap_or(Object::Null)),
        [other] => Err(unsupported(Builtin::First, other)),
        _ => Err(wrong_count(1, arguments)),
    }
}

fn last(arguments: &[Object]) -> Result<Object, EvalError> {
    match arguments {
        [Object::Array(array)] => Ok(array.last().cloned().unwrap_or(Object::Null)),
        [other] => Err(unsupported(Builtin::Last, other)),
        _ => Err(wrong_count(1, arguments)),
    }
}

fn rest(arguments: &[Object]) -> Result<Object, EvalError> {
    match arguments {
        [Object::Array(array)] => match array.as_slice() {
            [] => Ok(Object::Null),
            [_, tail @ ..] => Ok(Object::Array(tail.to_vec())),
        },
        [other] => Err(unsupported(Builtin::Rest, other)),
        _ => Err(wrong_count(1, arguments)),
    }
}

fn push(arguments: &[Object]) -> Result<Object, EvalError> {
    match arguments {
        [Object::Array(array), item] => {
            let mut array = array.clone();
            array.push(item.clone());
            Ok(Object::Array(array))
        }
        [other, _] => Err(unsupported(Builtin::Push, other)),
        _ => Err(wrong_count(2, arguments)),
    }
}

fn puts(arguments: &[Object]) -> Object {
    for argument in arguments {
        if let Object::Str(text) = argument {
            println!("{text}");
        } else {
            println!("{argument}");
        }
    }
    Object::Null
}

fn unsupported(builtin: Builtin, found: &Object) -> EvalError {
    EvalError::UnsupportedArgument {
        builtin,
        found: found.clone(),
    }
}

fn wrong_count(expected: usize, arguments: &[Object]) -> EvalError {
    EvalError::WrongArgumentCount {
        expected,
        found: arguments.len(),
    }
}
