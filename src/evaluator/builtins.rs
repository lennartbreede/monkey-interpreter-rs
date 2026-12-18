use super::EvalError;
use crate::object::{Builtin, Object};

pub(super) fn apply(builtin: Builtin, arguments: &[Object]) -> Result<Object, EvalError> {
    match builtin {
        Builtin::Len => len(arguments),
        Builtin::First => first(arguments),
        Builtin::Last => last(arguments),
        Builtin::Rest => rest(arguments),
        Builtin::Push => push(arguments),
        Builtin::Puts => puts(arguments),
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
        [Object::Array(items)] => Ok(items.first().cloned().unwrap_or(Object::Null)),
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
        [Object::Array(items)] => Ok(items.last().cloned().unwrap_or(Object::Null)),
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
        [Object::Array(items)] => match items.as_slice() {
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
        [Object::Array(items), item] => {
            let mut new_items = items.clone();
            new_items.push(item.clone());
            Ok(Object::Array(new_items))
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

fn puts(arguments: &[Object]) -> Result<Object, EvalError> {
    for argument in arguments {
        if let Object::Str(text) = argument {
            println!("{text}");
        } else {
            println!("{argument}");
        }
    }
    Ok(Object::Null)
}
