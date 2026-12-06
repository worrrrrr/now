use std::collections::HashMap;

use rust_decimal::Decimal;
use rust_decimal::prelude::{FromPrimitive, ToPrimitive};
use serde::Serialize;

use crate::error::{CalcError, CalcErrorKind, Span};
use crate::parser::{self, BinOp, Expr};
use crate::{eval, format, lexer};

#[derive(Debug, Clone, Serialize)]
pub struct Solutions {
    pub variable: String,
    pub roots: Vec<f64>,
    pub residuals: Vec<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MathOutcome {
    pub kind: String,
    pub input: String,
    pub variable: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expression: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub derivative: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    pub roots: Vec<f64>,
    pub residuals: Vec<f64>,
}

/// Solve one equation numerically over [min, max]. The equation may be written
/// as `left = right`; without `=`, the expression is solved against zero.
pub fn solve(
    input: &str,
    variable: &str,
    min: f64,
    max: f64,
    samples: usize,
) -> Result<Solutions, CalcError> {
    let tokens = lexer::lex(input)?;
    let (left, right) = if has_equals(&tokens) {
        parser::parse_equation(tokens)?
    } else {
        (parser::parse_tokens(tokens)?, number(Decimal::ZERO))
    };
    solve_between(&left, &right, variable, min, max, samples)
}

/// Symbolic derivative of one expression.
pub fn derivative(input: &str, variable: &str) -> Result<String, CalcError> {
    let tokens = lexer::lex(input)?;
    let expression = parser::parse_tokens(tokens)?;
    let variable = normalize_variable(variable);
    let derived = differentiate(&expression, &variable)?;
    Ok(render(&derived, 0))
}

pub struct DerivativeSolutions {
    pub derivative: String,
    pub solutions: Solutions,
}

/// Differentiate the left side of `left = right`, then solve `d(left) = right`.
pub fn derivative_solve(
    input: &str,
    variable: &str,
    min: f64,
    max: f64,
    samples: usize,
) -> Result<DerivativeSolutions, CalcError> {
    let tokens = lexer::lex(input)?;
    let (left, right) = parser::parse_equation(tokens)?;
    let variable = normalize_variable(variable);
    let derived = differentiate(&left, &variable)?;
    let rendered = render(&derived, 0);
    let solutions = solve_between(&derived, &right, &variable, min, max, samples)?;
    Ok(DerivativeSolutions {
        derivative: rendered,
        solutions,
    })
}

/// Auto-detect `diff ...`, `left = right`, or a plain expression.
pub fn math(
    input: &str,
    variable: &str,
    min: f64,
    max: f64,
    samples: usize,
) -> Result<MathOutcome, CalcError> {
    let trimmed = input.trim();
    let variable = normalize_variable(variable);
    let (command, rest) = split_first_word(trimmed);

    if command.eq_ignore_ascii_case("diff") && !rest.is_empty() {
        let tokens = lexer::lex(rest)?;
        if has_equals(&tokens) {
            let (left, right) = parser::parse_equation(tokens)?;
            let derived = differentiate(&left, &variable)?;
            let rendered = render(&derived, 0);
            let solutions = solve_between(&derived, &right, &variable, min, max, samples)?;
            return Ok(MathOutcome {
                kind: "derivative_solve".into(),
                input: trimmed.to_string(),
                variable,
                expression: Some(format!("{} = {}", render(&left, 0), render(&right, 0))),
                derivative: Some(rendered),
                value: None,
                roots: solutions.roots,
                residuals: solutions.residuals,
            });
        }
        let expression = parser::parse_tokens(tokens)?;
        let derived = differentiate(&expression, &variable)?;
        return Ok(MathOutcome {
            kind: "derivative".into(),
            input: trimmed.to_string(),
            variable,
            expression: Some(render(&expression, 0)),
            derivative: Some(render(&derived, 0)),
            value: None,
            roots: Vec::new(),
            residuals: Vec::new(),
        });
    }

    let tokens = lexer::lex(trimmed)?;
    if has_equals(&tokens) {
        let (left, right) = parser::parse_equation(tokens)?;
        let solutions = solve_between(&left, &right, &variable, min, max, samples)?;
        return Ok(MathOutcome {
            kind: "solve".into(),
            input: trimmed.to_string(),
            variable,
            expression: Some(format!("{} = {}", render(&left, 0), render(&right, 0))),
            derivative: None,
            value: None,
            roots: solutions.roots,
            residuals: solutions.residuals,
        });
    }

    let evaluated = crate::evaluate(trimmed)?;
    Ok(MathOutcome {
        kind: "evaluate".into(),
        input: trimmed.to_string(),
        variable,
        expression: Some(render(&parser::parse_tokens(tokens)?, 0)),
        derivative: None,
        value: Some(evaluated.display),
        roots: Vec::new(),
        residuals: Vec::new(),
    })
}

fn normalize_variable(variable: &str) -> String {
    variable.trim().to_ascii_lowercase()
}

fn split_first_word(input: &str) -> (&str, &str) {
    match input.split_once(char::is_whitespace) {
        Some((command, rest)) => (command, rest.trim()),
        None => (input, ""),
    }
}

fn has_equals(tokens: &[lexer::Token]) -> bool {
    tokens
        .iter()
        .any(|token| matches!(token.tok, lexer::Tok::Equals))
}

fn solve_between(
    left: &Expr,
    right: &Expr,
    variable: &str,
    min: f64,
    max: f64,
    samples: usize,
) -> Result<Solutions, CalcError> {
    if !min.is_finite() || !max.is_finite() || min >= max {
        return Err(CalcError::new(
            CalcErrorKind::DomainError,
            "search interval requires finite min < max",
            Span::new(0, 0),
        ));
    }
    let steps = samples.clamp(8, 100_000);
    let mut roots = Vec::new();
    let mut previous: Option<(f64, f64)> = None;

    for index in 0..=steps {
        let x = min + (max - min) * (index as f64 / steps as f64);
        let Some(value) = residual(left, right, variable, x) else {
            previous = None;
            continue;
        };
        if value.abs() <= 1e-10 {
            push_root(&mut roots, x);
        }
        if let Some((previous_x, previous_value)) = previous
            && previous_value * value < 0.0
            && let Some(root) = bisect(left, right, variable, previous_x, x)
        {
            push_root(&mut roots, root);
        }
        previous = Some((x, value));
    }

    roots.sort_by(|a, b| a.total_cmp(b));
    let residuals = roots
        .iter()
        .map(|root| residual(left, right, variable, *root).unwrap_or(f64::NAN))
        .collect();
    Ok(Solutions {
        variable: variable.to_string(),
        roots,
        residuals,
    })
}

fn push_root(roots: &mut Vec<f64>, root: f64) {
    let tolerance = 1e-7 * (1.0 + root.abs());
    if roots
        .iter()
        .any(|existing| (existing - root).abs() <= tolerance)
    {
        return;
    }
    roots.push(root);
}

fn bisect(left: &Expr, right: &Expr, variable: &str, mut low: f64, mut high: f64) -> Option<f64> {
    let mut low_value = residual(left, right, variable, low)?;
    for _ in 0..200 {
        let mid = (low + high) / 2.0;
        let mid_value = residual(left, right, variable, mid)?;
        if mid_value.abs() <= 1e-14 || (high - low).abs() <= 1e-13 {
            return Some(mid);
        }
        if low_value * mid_value <= 0.0 {
            high = mid;
        } else {
            low = mid;
            low_value = mid_value;
        }
    }
    Some((low + high) / 2.0)
}

fn residual(left: &Expr, right: &Expr, variable: &str, x: f64) -> Option<f64> {
    let mut variables = HashMap::new();
    variables.insert(variable.to_string(), Decimal::from_f64(x)?);
    let left = eval::eval(left, &variables).ok()?.to_f64()?;
    let right = eval::eval(right, &variables).ok()?.to_f64()?;
    Some(left - right)
}

fn differentiate(expr: &Expr, variable: &str) -> Result<Expr, CalcError> {
    match expr {
        Expr::Number(_) => Ok(number(Decimal::ZERO)),
        Expr::Variable(name) => Ok(number(if name == variable {
            Decimal::ONE
        } else {
            Decimal::ZERO
        })),
        Expr::Unary { neg, expr } => {
            let inner = differentiate(expr, variable)?;
            Ok(if *neg { negate(inner) } else { inner })
        }
        Expr::Percent(inner) => Ok(divide(
            differentiate(inner, variable)?,
            number(Decimal::ONE_HUNDRED),
        )),
        Expr::Binary {
            op,
            left,
            right,
            span,
        } => match op {
            BinOp::Add => Ok(add(
                differentiate(left, variable)?,
                differentiate(right, variable)?,
            )),
            BinOp::Sub => Ok(subtract(
                differentiate(left, variable)?,
                differentiate(right, variable)?,
            )),
            BinOp::Mul => {
                let left_derivative = differentiate(left, variable)?;
                let right_derivative = differentiate(right, variable)?;
                Ok(add(
                    multiply(left_derivative, (**right).clone()),
                    multiply((**left).clone(), right_derivative),
                ))
            }
            BinOp::Div => {
                let left_derivative = differentiate(left, variable)?;
                let right_derivative = differentiate(right, variable)?;
                Ok(divide(
                    subtract(
                        multiply(left_derivative, (**right).clone()),
                        multiply((**left).clone(), right_derivative),
                    ),
                    power((**right).clone(), number(Decimal::TWO)),
                ))
            }
            BinOp::Pow => differentiate_power(
                (**left).clone(),
                (**right).clone(),
                differentiate(left, variable)?,
                differentiate(right, variable)?,
                *span,
            ),
            BinOp::Mod => Err(CalcError::new(
                CalcErrorKind::UnsupportedOperation,
                "the remainder operator has no symbolic derivative",
                *span,
            )),
        },
        Expr::Call { name, args, span } => {
            if args.len() != 1 {
                if name == "pow" && args.len() == 2 {
                    return differentiate_power(
                        args[0].clone(),
                        args[1].clone(),
                        differentiate(&args[0], variable)?,
                        differentiate(&args[1], variable)?,
                        *span,
                    );
                }
                return Err(CalcError::new(
                    CalcErrorKind::UnsupportedOperation,
                    format!(
                        "no symbolic derivative for {name} with {} arguments",
                        args.len()
                    ),
                    *span,
                ));
            }
            let inner = args[0].clone();
            let inner_derivative = differentiate(&inner, variable)?;
            let derived = match name.as_str() {
                "sin" => multiply(call("cos", vec![inner], *span), inner_derivative),
                "cos" => multiply(negate(call("sin", vec![inner], *span)), inner_derivative),
                "tan" => divide(
                    inner_derivative,
                    power(call("cos", vec![inner], *span), number(Decimal::TWO)),
                ),
                "ln" => divide(inner_derivative, inner),
                "exp" => multiply(call("exp", vec![inner], *span), inner_derivative),
                "sqrt" => divide(
                    inner_derivative,
                    multiply(number(Decimal::TWO), call("sqrt", vec![inner], *span)),
                ),
                other => {
                    return Err(CalcError::new(
                        CalcErrorKind::UnsupportedOperation,
                        format!("no symbolic derivative for {other}"),
                        *span,
                    ));
                }
            };
            Ok(derived)
        }
    }
}

fn differentiate_power(
    base: Expr,
    exponent: Expr,
    base_derivative: Expr,
    exponent_derivative: Expr,
    span: Span,
) -> Result<Expr, CalcError> {
    if let Expr::Number(value) = exponent {
        if value.is_zero() {
            return Ok(number(Decimal::ZERO));
        }
        return Ok(multiply(
            multiply(number(value), power(base, number(value - Decimal::ONE))),
            base_derivative,
        ));
    }
    if let Expr::Number(value) = base {
        return Ok(multiply(
            multiply(
                power(number(value), exponent),
                call("ln", vec![number(value)], span),
            ),
            exponent_derivative,
        ));
    }
    Ok(multiply(
        power(base.clone(), exponent.clone()),
        add(
            multiply(exponent_derivative, call("ln", vec![base.clone()], span)),
            divide(multiply(exponent, base_derivative), base),
        ),
    ))
}

fn number(value: Decimal) -> Expr {
    Expr::Number(value)
}

fn is_number(expr: &Expr, expected: Decimal) -> bool {
    matches!(expr, Expr::Number(value) if *value == expected)
}

fn add(left: Expr, right: Expr) -> Expr {
    if is_number(&left, Decimal::ZERO) {
        return right;
    }
    if is_number(&right, Decimal::ZERO) {
        return left;
    }
    if let (Expr::Number(a), Expr::Number(b)) = (&left, &right)
        && let Some(value) = a.checked_add(*b)
    {
        return number(value);
    }
    Expr::Binary {
        op: BinOp::Add,
        left: Box::new(left),
        right: Box::new(right),
        span: Span::new(0, 0),
    }
}

fn subtract(left: Expr, right: Expr) -> Expr {
    if is_number(&right, Decimal::ZERO) {
        return left;
    }
    if is_number(&left, Decimal::ZERO) {
        return negate(right);
    }
    if let (Expr::Number(a), Expr::Number(b)) = (&left, &right)
        && let Some(value) = a.checked_sub(*b)
    {
        return number(value);
    }
    Expr::Binary {
        op: BinOp::Sub,
        left: Box::new(left),
        right: Box::new(right),
        span: Span::new(0, 0),
    }
}

fn multiply(left: Expr, right: Expr) -> Expr {
    if is_number(&left, Decimal::ZERO) || is_number(&right, Decimal::ZERO) {
        return number(Decimal::ZERO);
    }
    if is_number(&left, Decimal::ONE) {
        return right;
    }
    if is_number(&right, Decimal::ONE) {
        return left;
    }
    if let (Expr::Number(a), Expr::Number(b)) = (&left, &right)
        && let Some(value) = a.checked_mul(*b)
    {
        return number(value);
    }
    Expr::Binary {
        op: BinOp::Mul,
        left: Box::new(left),
        right: Box::new(right),
        span: Span::new(0, 0),
    }
}

fn divide(left: Expr, right: Expr) -> Expr {
    if is_number(&left, Decimal::ZERO) {
        return number(Decimal::ZERO);
    }
    if is_number(&right, Decimal::ONE) {
        return left;
    }
    Expr::Binary {
        op: BinOp::Div,
        left: Box::new(left),
        right: Box::new(right),
        span: Span::new(0, 0),
    }
}

fn power(base: Expr, exponent: Expr) -> Expr {
    if is_number(&exponent, Decimal::ONE) {
        return base;
    }
    if is_number(&exponent, Decimal::ZERO) {
        return number(Decimal::ONE);
    }
    if is_number(&base, Decimal::ONE) {
        return number(Decimal::ONE);
    }
    Expr::Binary {
        op: BinOp::Pow,
        left: Box::new(base),
        right: Box::new(exponent),
        span: Span::new(0, 0),
    }
}

fn negate(expr: Expr) -> Expr {
    match expr {
        Expr::Number(value) => number(-value),
        Expr::Unary { expr, .. } => *expr,
        other => Expr::Unary {
            neg: true,
            expr: Box::new(other),
        },
    }
}

fn call(name: &str, args: Vec<Expr>, span: Span) -> Expr {
    Expr::Call {
        name: name.to_string(),
        span,
        args,
    }
}

fn render(expr: &Expr, parent_precedence: u8) -> String {
    let (text, precedence) = match expr {
        Expr::Number(value) => (format::canonical(*value), 5),
        Expr::Variable(name) => (name.clone(), 5),
        Expr::Unary { neg, expr } => {
            let inner = render(expr, 4);
            if *neg {
                (format!("-{inner}"), 4)
            } else {
                (inner, 5)
            }
        }
        Expr::Binary {
            op, left, right, ..
        } => {
            let precedence = precedence(*op);
            let left_text = if matches!(op, BinOp::Pow) {
                render(left, 4)
            } else {
                render(left, precedence)
            };
            let right_text = if matches!(op, BinOp::Pow) {
                render(right, precedence)
            } else {
                render(right, precedence + 1)
            };
            let symbol = match op {
                BinOp::Add => "+",
                BinOp::Sub => "-",
                BinOp::Mul => "*",
                BinOp::Div => "/",
                BinOp::Mod => "%",
                BinOp::Pow => "^",
            };
            (format!("{left_text}{symbol}{right_text}"), precedence)
        }
        Expr::Percent(inner) => (format!("{}%", render(inner, 4)), 4),
        Expr::Call { name, args, .. } => (
            format!(
                "{name}({})",
                args.iter()
                    .map(|arg| render(arg, 0))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            5,
        ),
    };
    if precedence < parent_precedence {
        format!("({text})")
    } else {
        text
    }
}

fn precedence(op: BinOp) -> u8 {
    match op {
        BinOp::Add | BinOp::Sub => 1,
        BinOp::Mul | BinOp::Div | BinOp::Mod => 2,
        BinOp::Pow => 3,
    }
}
