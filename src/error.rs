use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectorError {
    EmptySignature,
    MissingParenthesis,
    EmptyName,
    InvalidName,
    EmptyParameter,
    InvalidParameter,
    TupleParameter,
}

impl fmt::Display for SelectorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            SelectorError::EmptySignature => "signature is empty",
            SelectorError::MissingParenthesis => "signature must contain a parameter list",
            SelectorError::EmptyName => "function name is empty",
            SelectorError::InvalidName => "function name contains invalid characters",
            SelectorError::EmptyParameter => "parameter list contains an empty entry",
            SelectorError::InvalidParameter => "parameter type contains invalid characters",
            SelectorError::TupleParameter => "tuple and nested parameter types are not supported",
        };
        f.write_str(message)
    }
}

impl std::error::Error for SelectorError {}
