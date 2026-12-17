use super::EvalError;
use crate::object::{Builtin, Object};

pub(super) fn apply(builtin: Builtin, arguments: &[Object]) -> Result<Object, EvalError> {
    match builtin {
        Builtin::Len => len(arguments),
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
