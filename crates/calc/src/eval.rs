use std::collections::HashMap;
use std::str::FromStr;

use rust_decimal::Decimal;

use crate::error::{CalcError, CalcErrorKind, Span};
use crate::functions;
use crate::parser::{BinOp, Expr};

pub(crate) fn eval(
    expr: &Expr,
    variables: &HashMap<String, Decimal>,
) -> Result<Decimal, CalcError> {
    match expr {
        Expr::Number(value) => Ok(*value),
        Expr::Variable(name) => variables
            .get(name)
            .copied()
            .or_else(|| constant(name))
            .ok_or_else(|| {
                CalcError::new(
                    CalcErrorKind::UnknownVariable,
                    format!("unknown variable '{name}'"),
                    Span::new(0, 0),
                )
            }),
        Expr::Unary { neg, expr } => {
            let value = eval(expr, variables)?;
            Ok(if *neg { -value } else { value })
        }
        Expr::Percent(inner) => {
            let value = eval(inner, variables)?;
            value.checked_div(Decimal::ONE_HUNDRED).ok_or_else(|| {
                CalcError::new(CalcErrorKind::Overflow, "percent overflow", Span::new(0, 0))
            })
        }
        Expr::Binary {
            op,
            left,
            right,
            span,
        } => {
            // Calculator percent semantics: 200 + 10% is 220, not 200.1.
            if matches!(op, BinOp::Add | BinOp::Sub)
                && let Expr::Percent(percent) = right.as_ref()
            {
                let base = eval(left, variables)?;
                let percent = eval(percent, variables)?;
                let delta = base
                    .checked_mul(percent)
                    .and_then(|value| value.checked_div(Decimal::ONE_HUNDRED))
                    .ok_or_else(|| {
                        CalcError::new(CalcErrorKind::Overflow, "percent overflow", *span)
                    })?;
                return if matches!(op, BinOp::Add) {
                    base.checked_add(delta).ok_or_else(|| {
                        CalcError::new(CalcErrorKind::Overflow, "arithmetic overflow", *span)
                    })
                } else {
                    base.checked_sub(delta).ok_or_else(|| {
                        CalcError::new(CalcErrorKind::Overflow, "arithmetic overflow", *span)
                    })
                };
            }
            let left = eval(left, variables)?;
            let right = eval(right, variables)?;
            binary(*op, left, right, *span)
        }
        Expr::Call { name, span, args } => {
            let values = args
                .iter()
                .map(|arg| eval(arg, variables))
                .collect::<Result<Vec<_>, _>>()?;
            functions::call(name, &values, *span)
        }
    }
}

fn constant(name: &str) -> Option<Decimal> {
    let value = match name {
        "pi" => "3.1415926535897932384626433833",
        "tau" => "6.2831853071795864769252867666",
        "e" => "2.7182818284590452353602874713",
        "phi" => "1.6180339887498948482045868344",
        _ => return None,
    };
    Decimal::from_str(value).ok()
}

fn binary(op: BinOp, left: Decimal, right: Decimal, span: Span) -> Result<Decimal, CalcError> {
    let overflow = || CalcError::new(CalcErrorKind::Overflow, "arithmetic overflow", span);
    match op {
        BinOp::Add => left.checked_add(right).ok_or_else(overflow),
        BinOp::Sub => left.checked_sub(right).ok_or_else(overflow),
        BinOp::Mul => left.checked_mul(right).ok_or_else(overflow),
        BinOp::Div => {
            if right.is_zero() {
                return Err(CalcError::new(
                    CalcErrorKind::DivisionByZero,
                    "cannot divide by zero",
                    span,
                ));
            }
            left.checked_div(right).ok_or_else(overflow)
        }
        BinOp::Mod => {
            if right.is_zero() {
                return Err(CalcError::new(
                    CalcErrorKind::DivisionByZero,
                    "cannot take a remainder by zero",
                    span,
                ));
            }
            left.checked_rem(right).ok_or_else(overflow)
        }
        BinOp::Pow => {
            use rust_decimal::MathematicalOps;
            left.checked_powd(right).ok_or_else(|| {
                CalcError::new(
                    CalcErrorKind::DomainError,
                    "exponentiation is outside the decimal domain",
                    span,
                )
            })
        }
    }
}
