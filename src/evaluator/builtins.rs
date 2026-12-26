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
        [other] => Err(EvalError::UnsupportedArgument {
            builtin: Builtin::Len,
            found: other.clone(),
        }),
        _ => Err(EvalError::WrongArgumentCount {
            expected: 1,
            found: arguments.len(),
        }),
    }
}

fn first(arguments: &[Object]) -> Result<Object, EvalError> {
    match arguments {
        [Object::Array(array)] => Ok(array.first().cloned().unwrap_or(Object::Null)),
        [other] => Err(EvalError::UnsupportedArgument {
            builtin: Builtin::First,
            found: other.clone(),
        }),
        _ => Err(EvalError::WrongArgumentCount {
            expected: 1,
            found: arguments.len(),
        }),
    }
}

fn last(arguments: &[Object]) -> Result<Object, EvalError> {
    match arguments {
        [Object::Array(array)] => Ok(array.last().cloned().unwrap_or(Object::Null)),
        [other] => Err(EvalError::UnsupportedArgument {
            builtin: Builtin::Last,
            found: other.clone(),
        }),
        _ => Err(EvalError::WrongArgumentCount {
            expected: 1,
            found: arguments.len(),
        }),
    }
}

fn rest(arguments: &[Object]) -> Result<Object, EvalError> {
    match arguments {
        [Object::Array(array)] => match array.as_slice() {
            [] => Ok(Object::Null),
            [_, tail @ ..] => Ok(Object::Array(tail.to_vec())),
        },
        [other] => Err(EvalError::UnsupportedArgument {
            builtin: Builtin::Rest,
            found: other.clone(),
        }),
        _ => Err(EvalError::WrongArgumentCount {
            expected: 1,
            found: arguments.len(),
        }),
    }
}

fn push(arguments: &[Object]) -> Result<Object, EvalError> {
    match arguments {
        [Object::Array(array), item] => {
            let mut array = array.clone();
            array.push(item.clone());
            Ok(Object::Array(array))
        }
        [other, _] => Err(EvalError::UnsupportedArgument {
            builtin: Builtin::Push,
            found: other.clone(),
        }),
        _ => Err(EvalError::WrongArgumentCount {
            expected: 2,
            found: arguments.len(),
        }),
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
