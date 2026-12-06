use rust_decimal::prelude::{FromPrimitive, ToPrimitive};
use rust_decimal::{Decimal, MathematicalOps, RoundingStrategy};

use crate::error::{CalcError, CalcErrorKind, Span};

pub(crate) fn call(name: &str, args: &[Decimal], span: Span) -> Result<Decimal, CalcError> {
    match name {
        "sqrt" => unary(name, args, span, |v| {
            v.sqrt()
                .ok_or_else(|| domain("sqrt needs a non-negative argument", span))
        }),
        "abs" => unary(name, args, span, |v| Ok(v.abs())),
        "floor" => unary(name, args, span, |v| Ok(v.floor())),
        "ceil" => unary(name, args, span, |v| Ok(v.ceil())),
        "ln" => unary(name, args, span, |v| {
            if v <= Decimal::ZERO {
                Err(domain("ln needs a positive argument", span))
            } else {
                Ok(v.ln())
            }
        }),
        "log10" => unary(name, args, span, |v| {
            if v <= Decimal::ZERO {
                Err(domain("log10 needs a positive argument", span))
            } else {
                Ok(v.log10())
            }
        }),
        "exp" => unary(name, args, span, |v| Ok(v.exp())),
        "percent" => unary(name, args, span, |v| {
            v.checked_div(Decimal::ONE_HUNDRED)
                .ok_or_else(|| domain("percent overflow", span))
        }),
        "round" => match args {
            [value] => Ok(value.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)),
            [value, places] => {
                let dp = decimal_to_u32(*places, span)?;
                Ok(value.round_dp_with_strategy(dp, RoundingStrategy::MidpointAwayFromZero))
            }
            _ => Err(arity(name, "1 or 2", args.len(), span)),
        },
        "min" => fold(name, args, span, |a, b| if a <= b { a } else { b }),
        "max" => fold(name, args, span, |a, b| if a >= b { a } else { b }),
        "pow" => match args {
            [base, exp] => base
                .checked_powd(*exp)
                .ok_or_else(|| domain("exponentiation is outside the decimal domain", span)),
            _ => Err(arity(name, "2", args.len(), span)),
        },
        "mod" => match args {
            [a, b] if b.is_zero() => Err(domain("cannot take a remainder by zero", span)),
            [a, b] => a
                .checked_rem(*b)
                .ok_or_else(|| domain("remainder overflow", span)),
            _ => Err(arity(name, "2", args.len(), span)),
        },
        "sin" => unary(name, args, span, |v| {
            Ok(from_f64(to_f64(v, span)?.to_radians().sin()))
        }),
        "cos" => unary(name, args, span, |v| {
            Ok(from_f64(to_f64(v, span)?.to_radians().cos()))
        }),
        "tan" => unary(name, args, span, |v| {
            Ok(from_f64(to_f64(v, span)?.to_radians().tan()))
        }),
        "asin" => unary(name, args, span, |v| {
            let value = to_f64(v, span)?;
            if !(-1.0..=1.0).contains(&value) {
                return Err(domain("asin expects -1..1", span));
            }
            Ok(from_f64(value.asin().to_degrees()))
        }),
        "acos" => unary(name, args, span, |v| {
            let value = to_f64(v, span)?;
            if !(-1.0..=1.0).contains(&value) {
                return Err(domain("acos expects -1..1", span));
            }
            Ok(from_f64(value.acos().to_degrees()))
        }),
        "atan" => unary(name, args, span, |v| {
            Ok(from_f64(to_f64(v, span)?.atan().to_degrees()))
        }),
        "log" => match args {
            [value, base] => {
                if *value <= Decimal::ZERO || *base <= Decimal::ZERO || *base == Decimal::ONE {
                    return Err(domain(
                        "log expects value > 0 and base > 0, base != 1",
                        span,
                    ));
                }
                Ok((value.ln() / base.ln()).round_dp(12))
            }
            _ => Err(arity(name, "2", args.len(), span)),
        },
        "factorial" => unary(name, args, span, |v| {
            let n = whole_u64(v, 100, span)?;
            let mut result = Decimal::ONE;
            for i in 2..=n {
                result = result
                    .checked_mul(Decimal::from(i))
                    .ok_or_else(|| domain("factorial overflow", span))?;
            }
            Ok(result)
        }),
        "gcd" => match args {
            [a, b] => Ok(Decimal::from(gcd(
                whole_u64(*a, u64::MAX, span)?,
                whole_u64(*b, u64::MAX, span)?,
            ))),
            _ => Err(arity(name, "2", args.len(), span)),
        },
        "lcm" => match args {
            [a, b] => {
                let a = whole_u64(*a, u64::MAX, span)?;
                let b = whole_u64(*b, u64::MAX, span)?;
                if a == 0 || b == 0 {
                    Ok(Decimal::ZERO)
                } else {
                    Ok(Decimal::from(a / gcd(a, b) * b))
                }
            }
            _ => Err(arity(name, "2", args.len(), span)),
        },
        "clamp" => match args {
            [value, low, high] => {
                if low > high {
                    return Err(domain("clamp expects low <= high", span));
                }
                Ok((*value).max(*low).min(*high))
            }
            _ => Err(arity(name, "3", args.len(), span)),
        },
        "sum" => fold_all(name, args, span, Decimal::ZERO, |acc, value| acc + value),
        "product" => fold_all(name, args, span, Decimal::ONE, |acc, value| acc * value),
        "avg" => {
            if args.is_empty() {
                return Err(arity(name, "1 or more", 0, span));
            }
            let sum = args.iter().fold(Decimal::ZERO, |acc, value| acc + *value);
            Ok(sum / Decimal::from(args.len()))
        }
        "sign" => unary(name, args, span, |v| {
            Ok(if v > Decimal::ZERO {
                Decimal::ONE
            } else if v < Decimal::ZERO {
                -Decimal::ONE
            } else {
                Decimal::ZERO
            })
        }),
        "trunc" => unary(name, args, span, |v| Ok(v.trunc())),
        "frac" => unary(name, args, span, |v| Ok(v.fract())),
        "hypot" => match args {
            [a, b] => Ok(from_f64(to_f64(*a, span)?.hypot(to_f64(*b, span)?))),
            _ => Err(arity(name, "2", args.len(), span)),
        },
        "root" => match args {
            [value, degree] => {
                let n = to_f64(*degree, span)?;
                if n == 0.0 {
                    return Err(domain("root degree must not be zero", span));
                }
                Ok(from_f64(to_f64(*value, span)?.powf(1.0 / n)))
            }
            _ => Err(arity(name, "2", args.len(), span)),
        },
        "percent_of" => match args {
            [_, whole] if whole.is_zero() => Err(domain("percent_of needs a non-zero whole", span)),
            [part, whole] => Ok(*part / *whole * Decimal::ONE_HUNDRED),
            _ => Err(arity(name, "2", args.len(), span)),
        },
        "vat" => match args {
            [amount] => Ok(*amount * Decimal::new(107, 2)),
            [amount, rate] => Ok(*amount * (Decimal::ONE + *rate / Decimal::ONE_HUNDRED)),
            _ => Err(arity(name, "1 or 2", args.len(), span)),
        },
        "compound" => match args {
            [principal, rate, years] => {
                let factor = Decimal::ONE + *rate / Decimal::ONE_HUNDRED;
                factor
                    .checked_powd(*years)
                    .and_then(|growth| principal.checked_mul(growth))
                    .ok_or_else(|| domain("compound overflow", span))
            }
            _ => Err(arity(name, "3", args.len(), span)),
        },
        "simple_interest" => match args {
            [principal, rate, years] => Ok(*principal * *rate * *years / Decimal::ONE_HUNDRED),
            _ => Err(arity(name, "3", args.len(), span)),
        },
        other => Err(CalcError::new(
            CalcErrorKind::UnknownFunction,
            format!("unknown function '{other}'"),
            span,
        )),
    }
}

fn unary(
    name: &str,
    args: &[Decimal],
    span: Span,
    f: impl Fn(Decimal) -> Result<Decimal, CalcError>,
) -> Result<Decimal, CalcError> {
    match args {
        [value] => f(*value),
        _ => Err(arity(name, "1", args.len(), span)),
    }
}

fn fold(
    name: &str,
    args: &[Decimal],
    span: Span,
    f: impl Fn(Decimal, Decimal) -> Decimal,
) -> Result<Decimal, CalcError> {
    if args.len() < 2 {
        return Err(arity(name, "2 or more", args.len(), span));
    }
    Ok(args[1..].iter().fold(args[0], |acc, value| f(acc, *value)))
}

fn decimal_to_u32(value: Decimal, span: Span) -> Result<u32, CalcError> {
    if value.scale() != 0 || value < Decimal::ZERO || value > Decimal::from(28u32) {
        return Err(domain(
            "decimal places must be a whole number from 0 to 28",
            span,
        ));
    }
    value
        .to_u32()
        .ok_or_else(|| domain("invalid decimal places", span))
}

fn arity(name: &str, expected: &str, actual: usize, span: Span) -> CalcError {
    CalcError::new(
        CalcErrorKind::WrongArity,
        format!("{name} expects {expected} argument(s), got {actual}"),
        span,
    )
}

fn domain(message: &str, span: Span) -> CalcError {
    CalcError::new(CalcErrorKind::DomainError, message, span)
}

fn to_f64(value: Decimal, span: Span) -> Result<f64, CalcError> {
    value
        .to_f64()
        .ok_or_else(|| domain("value is outside the float range", span))
}

fn from_f64(value: f64) -> Decimal {
    Decimal::from_f64(value)
        .unwrap_or(Decimal::ZERO)
        .round_dp(12)
}

fn whole_u64(value: Decimal, max: u64, span: Span) -> Result<u64, CalcError> {
    if value.scale() != 0 || value < Decimal::ZERO {
        return Err(domain("expected a non-negative whole number", span));
    }
    let number = value
        .to_u64()
        .ok_or_else(|| domain("number is too large", span))?;
    if number > max {
        return Err(domain("number is too large", span));
    }
    Ok(number)
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let next = a % b;
        a = b;
        b = next;
    }
    a
}

fn fold_all(
    name: &str,
    args: &[Decimal],
    span: Span,
    initial: Decimal,
    f: impl Fn(Decimal, Decimal) -> Decimal,
) -> Result<Decimal, CalcError> {
    if args.is_empty() {
        return Err(arity(name, "1 or more", 0, span));
    }
    Ok(args.iter().fold(initial, |acc, value| f(acc, *value)))
}
