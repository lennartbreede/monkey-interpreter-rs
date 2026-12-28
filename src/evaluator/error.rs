use std::fmt;

use crate::ast::{InfixOperator, PrefixOperator};
use crate::object::{Builtin, Object};

#[derive(Debug, PartialEq)]
pub enum EvalError {
    MismatchedTypes {
        left: Object,
        operator: InfixOperator,
        right: Object,
    },
    UnsupportedPrefixOperator {
        operator: PrefixOperator,
        operand: Object,
    },
    UnsupportedInfixOperator {
        left: Object,
        operator: InfixOperator,
        right: Object,
    },
    UnknownIdentifier(String),
    ExpectedFunction {
        found: Object,
    },
    WrongArgumentCount {
        expected: usize,
        found: usize,
    },
    UnsupportedArgument {
        builtin: Builtin,
        found: Object,
    },
    IndexOutOfBounds(i64),
    UnsupportedIndex {
        left: Object,
        index: Object,
    },
    UnsupportedHashKey(Object),
    UnsupportedUnquote(Object),
    ExpectedQuote {
        found: Object,
    },
}

impl fmt::Display for EvalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EvalError::MismatchedTypes {
                left,
                operator,
                right,
            } => write!(
                f,
                "mismatched types: `{}` {operator} `{}`",
                left.type_name(),
                right.type_name()
            ),
            EvalError::UnsupportedPrefixOperator { operator, operand } => {
                write!(
                    f,
                    "cannot apply unary operator `{operator}` to `{}`",
                    operand.type_name()
                )
            }
            EvalError::UnsupportedInfixOperator {
                left,
                operator,
                right,
            } => write!(
                f,
                "cannot apply binary operator `{operator}` to `{}` and `{}`",
                left.type_name(),
                right.type_name()
            ),
            EvalError::UnknownIdentifier(name) => write!(f, "cannot find `{name}` in this scope"),
            EvalError::ExpectedFunction { found } => {
                write!(f, "expected function, found `{}`", found.type_name())
            }
            EvalError::WrongArgumentCount { expected, found } => {
                let suffix = if *expected == 1 { "" } else { "s" };
                write!(f, "expected {expected} argument{suffix}, found {found}")
            }
            EvalError::UnsupportedArgument { builtin, found } => {
                write!(
                    f,
                    "argument to `{}` not supported, found `{}`",
                    builtin.name(),
                    found.type_name(),
                )
            }
            EvalError::IndexOutOfBounds(index) => write!(f, "index `{index}` out of bounds"),
            EvalError::UnsupportedIndex { left, index } => {
                write!(
                    f,
                    "cannot index `{}` with `{}`",
                    left.type_name(),
                    index.type_name()
                )
            }
            EvalError::UnsupportedHashKey(object) => {
                write!(f, "hash key not supported, found `{}`", object.type_name())
            }
            EvalError::UnsupportedUnquote(object) => {
                write!(f, "unquote not supported, found `{}`", object.type_name())
            }
            EvalError::ExpectedQuote { found } => {
                write!(f, "expected quote, found `{}`", found.type_name())
            }
        }
    }
}

impl std::error::Error for EvalError {}
