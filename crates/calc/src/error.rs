use serde::{Serialize, Serializer};
use std::fmt;

/// Byte offsets into the original expression. End is exclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub const fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalcErrorKind {
    UnexpectedCharacter,
    UnexpectedToken,
    UnexpectedEnd,
    UnclosedParenthesis,
    UnknownFunction,
    WrongArity,
    DivisionByZero,
    Overflow,
    DomainError,
    UnknownVariable,
    UnsupportedOperation,
}

impl CalcErrorKind {
    pub const fn code(self) -> &'static str {
        match self {
            Self::UnexpectedCharacter => "unexpected_character",
            Self::UnexpectedToken => "unexpected_token",
            Self::UnexpectedEnd => "unexpected_end",
            Self::UnclosedParenthesis => "unclosed_parenthesis",
            Self::UnknownFunction => "unknown_function",
            Self::WrongArity => "wrong_arity",
            Self::DivisionByZero => "division_by_zero",
            Self::Overflow => "overflow",
            Self::DomainError => "domain_error",
            Self::UnknownVariable => "unknown_variable",
            Self::UnsupportedOperation => "unsupported_operation",
        }
    }
}

#[derive(Debug, Clone)]
pub struct CalcError {
    kind: CalcErrorKind,
    message: String,
    span: Span,
}

impl CalcError {
    pub fn new(kind: CalcErrorKind, message: impl Into<String>, span: Span) -> Self {
        Self {
            kind,
            message: message.into(),
            span,
        }
    }

    pub const fn kind_code(&self) -> &'static str {
        self.kind.code()
    }

    pub const fn span(&self) -> Span {
        self.span
    }

    pub const fn kind(&self) -> CalcErrorKind {
        self.kind
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} ({}..{})",
            self.message, self.span.start, self.span.end
        )
    }
}

impl std::error::Error for CalcError {}

impl Serialize for CalcError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("CalcError", 3)?;
        state.serialize_field("code", self.kind_code())?;
        state.serialize_field("message", &self.message)?;
        state.serialize_field("span", &self.span)?;
        state.end()
    }
}
