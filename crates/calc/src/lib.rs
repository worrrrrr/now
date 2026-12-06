//! Exact decimal expression engine. No I/O, no time, no database.

mod calculus;
pub mod detect;
mod error;
mod eval;
mod format;
mod functions;
mod lexer;
pub mod number;
mod parser;
pub mod symbolic;

use std::collections::HashMap;

pub use symbolic::{SolveOutcome, SymExpr};

use rust_decimal::Decimal;
use serde::Serialize;

pub use calculus::{
    DerivativeSolutions, MathOutcome, Solutions, derivative, derivative_solve, math, solve,
};
pub use error::{CalcError, CalcErrorKind, Span};

/// The exact value plus its canonical, human-readable representation.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Evaluated {
    pub value: Decimal,
    pub display: String,
}

/// Stateful calculator: variables survive between evaluations, and `ans` always
/// holds the previous result.
#[derive(Debug, Clone, Default)]
pub struct CalcEngine {
    variables: HashMap<String, Decimal>,
}

impl CalcEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn variable(&self, name: &str) -> Option<Decimal> {
        self.variables.get(name).copied()
    }

    pub fn variables(&self) -> &HashMap<String, Decimal> {
        &self.variables
    }

    pub fn set_variable(&mut self, name: impl Into<String>, value: Decimal) {
        self.variables.insert(name.into(), value);
    }

    pub fn eval(&mut self, input: &str) -> Result<Evaluated, CalcError> {
        let tokens = lexer::lex(input)?;
        let (name, expr) = parser::parse_statement(tokens)?;
        let value = eval::eval(&expr, &self.variables)?;
        if let Some(name) = name {
            self.variables.insert(name, value);
        }
        self.variables.insert("ans".to_string(), value);
        Ok(Evaluated {
            value,
            display: format::canonical(value),
        })
    }
}

/// Stateless convenience wrapper. Assignments still work and are scoped to this call.
pub fn evaluate(input: &str) -> Result<Evaluated, CalcError> {
    CalcEngine::new().eval(input)
}
