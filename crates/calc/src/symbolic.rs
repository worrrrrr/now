//! Exact symbolic algebra: rational coefficients, expand, factor, solve, diff.
//!
//! The engine is deliberately narrower than SymPy: one variable for polynomial
//! factoring and solving, real roots only, and no transcendental identities.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};
use rust_decimal::Decimal;

use crate::error::{CalcError, CalcErrorKind, Span};
use crate::lexer;
use crate::number;
use crate::parser::{self, BinOp, Expr as Ast};

pub type Rat = BigRational;

const MAX_TERMS: usize = 20_000;
const MAX_POLY_DEGREE: u32 = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FnName {
    Sqrt,
    Sin,
    Cos,
    Tan,
    Ln,
    Exp,
    Abs,
}

impl FnName {
    fn parse(name: &str) -> Option<Self> {
        match name {
            "sqrt" => Some(Self::Sqrt),
            "sin" => Some(Self::Sin),
            "cos" => Some(Self::Cos),
            "tan" => Some(Self::Tan),
            "ln" => Some(Self::Ln),
            "exp" => Some(Self::Exp),
            "abs" => Some(Self::Abs),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Sqrt => "sqrt",
            Self::Sin => "sin",
            Self::Cos => "cos",
            Self::Tan => "tan",
            Self::Ln => "ln",
            Self::Exp => "exp",
            Self::Abs => "abs",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SymExpr {
    Num(Rat),
    Var(String),
    Add(Vec<SymExpr>),
    Mul(Vec<SymExpr>),
    Pow(Box<SymExpr>, Box<SymExpr>),
    Fn(FnName, Vec<SymExpr>),
}

impl fmt::Display for SymExpr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&render(self, 0))
    }
}

fn rational(value: Rat) -> SymExpr {
    SymExpr::Num(value)
}

fn integer(value: impl Into<BigInt>) -> SymExpr {
    SymExpr::Num(Rat::from_integer(value.into()))
}

fn num_zero() -> SymExpr {
    integer(0)
}

fn num_one() -> SymExpr {
    integer(1)
}

fn var(name: &str) -> SymExpr {
    SymExpr::Var(name.to_string())
}

fn add(terms: Vec<SymExpr>) -> SymExpr {
    add_normalized(terms.into_iter().map(simplify).collect())
}

fn mul(factors: Vec<SymExpr>) -> SymExpr {
    mul_normalized(factors.into_iter().map(simplify).collect())
}

fn pow(base: SymExpr, exponent: SymExpr) -> SymExpr {
    pow_normalized(simplify(base), simplify(exponent))
}

fn function(name: FnName, args: Vec<SymExpr>) -> SymExpr {
    fn_normalized(name, args.into_iter().map(simplify).collect())
}

fn negate(expr: SymExpr) -> SymExpr {
    mul(vec![integer(-1), expr])
}

fn unsupported(message: impl Into<String>) -> CalcError {
    CalcError::new(
        CalcErrorKind::UnsupportedOperation,
        message,
        Span::new(0, 0),
    )
}

fn decimal_to_rat(value: Decimal) -> Rat {
    let denominator = BigInt::from(10u32).pow(value.scale());
    Rat::new(BigInt::from(value.mantissa()), denominator)
}

pub fn parse(input: &str) -> Result<SymExpr, CalcError> {
    let tokens = lexer::lex(input)?;
    let ast = parser::parse_tokens(tokens)?;
    from_ast(&ast)
}

pub fn parse_equation(input: &str) -> Result<(SymExpr, SymExpr), CalcError> {
    let tokens = lexer::lex(input)?;
    if tokens
        .iter()
        .any(|token| matches!(token.tok, lexer::Tok::Equals))
    {
        let (left, right) = parser::parse_equation(tokens)?;
        Ok((from_ast(&left)?, from_ast(&right)?))
    } else {
        Ok((from_ast(&parser::parse_tokens(tokens)?)?, num_zero()))
    }
}

fn from_ast(ast: &Ast) -> Result<SymExpr, CalcError> {
    match ast {
        Ast::Number(value) => Ok(rational(decimal_to_rat(*value))),
        Ast::Variable(name) => Ok(var(name)),
        Ast::Unary { neg, expr } => {
            let inner = from_ast(expr)?;
            Ok(if *neg { negate(inner) } else { inner })
        }
        Ast::Percent(inner) => Ok(mul(vec![
            from_ast(inner)?,
            rational(Rat::new(BigInt::one(), BigInt::from(100))),
        ])),
        Ast::Binary {
            op, left, right, ..
        } => {
            let left = from_ast(left)?;
            let right = from_ast(right)?;
            Ok(match op {
                BinOp::Add => add(vec![left, right]),
                BinOp::Sub => add(vec![left, negate(right)]),
                BinOp::Mul => mul(vec![left, right]),
                BinOp::Div => mul(vec![left, pow(right, integer(-1))]),
                BinOp::Mod => {
                    return Err(unsupported("remainder has no symbolic form"));
                }
                BinOp::Pow => pow(left, right),
            })
        }
        Ast::Call { name, args, .. } => {
            let args = args.iter().map(from_ast).collect::<Result<Vec<_>, _>>()?;
            if name == "pow" && args.len() == 2 {
                let mut iter = args.into_iter();
                let base = iter.next().expect("checked arity");
                let exponent = iter.next().expect("checked arity");
                return Ok(pow(base, exponent));
            }
            let name = FnName::parse(name)
                .ok_or_else(|| unsupported(format!("no symbolic support for function '{name}'")))?;
            Ok(function(name, args))
        }
    }
}

pub fn simplify(expr: SymExpr) -> SymExpr {
    match expr {
        SymExpr::Num(_) | SymExpr::Var(_) => expr,
        SymExpr::Add(terms) => add_normalized(terms.into_iter().map(simplify).collect::<Vec<_>>()),
        SymExpr::Mul(factors) => {
            mul_normalized(factors.into_iter().map(simplify).collect::<Vec<_>>())
        }
        SymExpr::Pow(base, exponent) => pow_normalized(simplify(*base), simplify(*exponent)),
        SymExpr::Fn(name, args) => {
            fn_normalized(name, args.into_iter().map(simplify).collect::<Vec<_>>())
        }
    }
}

fn add_normalized(terms: Vec<SymExpr>) -> SymExpr {
    let mut coefficients: BTreeMap<SymExpr, Rat> = BTreeMap::new();
    for term in terms {
        collect_term(term, &mut coefficients);
    }
    let mut parts = Vec::new();
    for (base, coefficient) in coefficients {
        if coefficient.is_zero() {
            continue;
        }
        parts.push(scale(base, coefficient));
    }
    parts.sort();
    match parts.len() {
        0 => num_zero(),
        1 => parts.pop().expect("one part"),
        _ => SymExpr::Add(parts),
    }
}

fn collect_term(term: SymExpr, coefficients: &mut BTreeMap<SymExpr, Rat>) {
    match term {
        SymExpr::Add(inner) => {
            for term in inner {
                collect_term(term, coefficients);
            }
        }
        SymExpr::Mul(factors) => {
            let (coefficient, rest) = split_mul(factors);
            if rest.len() == 1
                && let SymExpr::Add(inner) = &rest[0]
            {
                for term in inner {
                    collect_term(scale(term.clone(), coefficient.clone()), coefficients);
                }
                return;
            }
            *coefficients
                .entry(mul_normalized(rest))
                .or_insert_with(Rat::zero) += coefficient;
        }
        SymExpr::Num(value) => {
            *coefficients.entry(num_one()).or_insert_with(Rat::zero) += value;
        }
        other => {
            *coefficients.entry(other).or_insert_with(Rat::zero) += Rat::one();
        }
    }
}

fn split_mul(factors: Vec<SymExpr>) -> (Rat, Vec<SymExpr>) {
    let mut coefficient = Rat::one();
    let mut rest = Vec::new();
    for factor in factors {
        match factor {
            SymExpr::Num(value) => coefficient *= value,
            other => rest.push(other),
        }
    }
    (coefficient, rest)
}

fn scale(base: SymExpr, coefficient: Rat) -> SymExpr {
    if coefficient.is_one() {
        return base;
    }
    if coefficient.is_zero() {
        return num_zero();
    }
    match base {
        SymExpr::Num(value) => rational(coefficient * value),
        SymExpr::Mul(mut factors) => {
            factors.push(rational(coefficient));
            factors.sort();
            SymExpr::Mul(factors)
        }
        other => SymExpr::Mul(vec![rational(coefficient), other]),
    }
}

fn mul_normalized(factors: Vec<SymExpr>) -> SymExpr {
    let mut coefficient = Rat::one();
    let mut powers: BTreeMap<SymExpr, Rat> = BTreeMap::new();
    let mut opaque: BTreeMap<SymExpr, Rat> = BTreeMap::new();
    for factor in factors {
        match factor {
            SymExpr::Mul(inner) => {
                for factor in inner {
                    absorb(factor, &mut coefficient, &mut powers, &mut opaque);
                }
            }
            other => absorb(other, &mut coefficient, &mut powers, &mut opaque),
        }
    }
    if coefficient.is_zero() {
        return num_zero();
    }
    let mut parts = Vec::new();
    for (base, exponent) in powers {
        if exponent.is_zero() {
            continue;
        }
        if exponent.is_one() {
            parts.push(base);
        } else {
            parts.push(SymExpr::Pow(Box::new(base), Box::new(rational(exponent))));
        }
    }
    for (factor, count) in opaque {
        let times = count.to_u32().unwrap_or(1).min(1_000);
        for _ in 0..times {
            parts.push(factor.clone());
        }
    }
    parts.sort();
    if !coefficient.is_one() || parts.is_empty() {
        parts.insert(0, rational(coefficient));
    }
    match parts.len() {
        0 => num_one(),
        1 => parts.pop().expect("one part"),
        _ => SymExpr::Mul(parts),
    }
}

fn absorb(
    factor: SymExpr,
    coefficient: &mut Rat,
    powers: &mut BTreeMap<SymExpr, Rat>,
    opaque: &mut BTreeMap<SymExpr, Rat>,
) {
    match factor {
        SymExpr::Num(value) => *coefficient *= value,
        SymExpr::Pow(base, exponent) => match *exponent {
            SymExpr::Num(value) if value.is_integer() => {
                *powers.entry(*base).or_insert_with(Rat::zero) += value;
            }
            other => {
                *opaque
                    .entry(SymExpr::Pow(base, Box::new(other)))
                    .or_insert_with(Rat::zero) += Rat::one();
            }
        },
        other => {
            *powers.entry(other).or_insert_with(Rat::zero) += Rat::one();
        }
    }
}

fn pow_normalized(base: SymExpr, exponent: SymExpr) -> SymExpr {
    if let SymExpr::Num(value) = &exponent {
        if value.is_zero() {
            return num_one();
        }
        if value.is_one() {
            return base;
        }
    }
    if let SymExpr::Num(value) = &base
        && value.is_one()
    {
        return num_one();
    }
    if let (SymExpr::Num(base_value), SymExpr::Num(exponent_value)) = (&base, &exponent) {
        if exponent_value.is_integer() {
            if let Some(power) = exponent_value.to_integer().to_i64()
                && power.abs() <= 10_000
            {
                return rational(base_value.pow(power as i32));
            }
        } else if let Some(exact) = exact_rational_pow(base_value, exponent_value) {
            return rational(exact);
        }
    }
    if let SymExpr::Pow(inner, inner_exponent) = &base
        && let SymExpr::Num(exponent_value) = &exponent
        && exponent_value.is_integer()
    {
        let combined = mul_normalized(vec![(**inner_exponent).clone(), exponent.clone()]);
        return pow_normalized((**inner).clone(), combined);
    }
    SymExpr::Pow(Box::new(base), Box::new(exponent))
}

fn fn_normalized(name: FnName, args: Vec<SymExpr>) -> SymExpr {
    if args.len() == 1
        && let SymExpr::Num(value) = &args[0]
    {
        match name {
            FnName::Sqrt => {
                if value.is_negative() {
                    return SymExpr::Fn(name, args);
                }
                if let Some(root) = exact_sqrt(value) {
                    return rational(root);
                }
                if let Some((coefficient, radicand)) = simplify_radical(value) {
                    let root = SymExpr::Fn(FnName::Sqrt, vec![rational(radicand)]);
                    return mul_normalized(vec![rational(coefficient), root]);
                }
            }
            FnName::Abs => return rational(value.abs()),
            FnName::Ln if value.is_one() => return num_zero(),
            FnName::Exp if value.is_zero() => return num_one(),
            FnName::Sin | FnName::Tan if value.is_zero() => return num_zero(),
            FnName::Cos if value.is_zero() => return num_one(),
            _ => {}
        }
    }
    SymExpr::Fn(name, args)
}

/// Pull every square factor out of a square root: sqrt(8) -> 2*sqrt(2).
fn simplify_radical(value: &Rat) -> Option<(Rat, Rat)> {
    if value.is_zero() || value.is_negative() {
        return None;
    }
    let product = value.numer() * value.denom();
    let mut outside = BigInt::one();
    let mut inside = BigInt::one();
    for (prime, power) in number::factor_integer(&product) {
        let pair = power / 2;
        if pair > 0 {
            outside *= prime.pow(pair);
        }
        if power % 2 == 1 {
            inside *= &prime;
        }
    }
    let radicand = Rat::from_integer(inside);
    if radicand.is_one() {
        return Some((Rat::new(outside, value.denom().clone()), Rat::one()));
    }
    Some((Rat::new(outside, value.denom().clone()), radicand))
}

fn exact_sqrt(value: &Rat) -> Option<Rat> {
    if value.is_negative() {
        return None;
    }
    let numerator = root_exact(value.numer(), 2)?;
    let denominator = root_exact(value.denom(), 2)?;
    Some(Rat::new(numerator, denominator))
}

fn root_exact(value: &BigInt, degree: u32) -> Option<BigInt> {
    if degree == 0 {
        return None;
    }
    if value.is_negative() && degree.is_multiple_of(2) {
        return None;
    }
    let negative = value.is_negative();
    let root = value.abs().nth_root(degree);
    if root.pow(degree) != value.abs() {
        return None;
    }
    Some(if negative { -root } else { root })
}

fn exact_rational_pow(base: &Rat, exponent: &Rat) -> Option<Rat> {
    if exponent.is_integer() {
        return None;
    }
    let degree = exponent.denom().to_u32()?;
    if degree == 0 || degree > 64 {
        return None;
    }
    let numerator = root_exact(base.numer(), degree)?;
    let denominator = root_exact(base.denom(), degree)?;
    let root = Rat::new(numerator, denominator);
    let power = exponent.numer().to_i32()?;
    if power.abs() > 10_000 {
        return None;
    }
    Some(root.pow(power))
}

pub fn expand(expr: &SymExpr) -> Result<SymExpr, CalcError> {
    Ok(simplify(expand_inner(expr)?))
}

fn expand_inner(expr: &SymExpr) -> Result<SymExpr, CalcError> {
    match expr {
        SymExpr::Add(terms) => Ok(add_normalized(
            terms
                .iter()
                .map(expand_inner)
                .collect::<Result<Vec<_>, _>>()?,
        )),
        SymExpr::Mul(factors) => {
            let mut accumulated = num_one();
            for factor in factors {
                let factor = expand_inner(factor)?;
                accumulated = distribute(accumulated, factor)?;
            }
            Ok(accumulated)
        }
        SymExpr::Pow(base, exponent) => {
            let base = expand_inner(base)?;
            let exponent = expand_inner(exponent)?;
            if let SymExpr::Num(value) = &exponent
                && value.is_integer()
                && !value.is_negative()
            {
                let power = value
                    .to_integer()
                    .to_u32()
                    .ok_or_else(|| unsupported("exponent is too large to expand"))?;
                if power > 64 {
                    return Err(unsupported("exponent above 64 is not expanded"));
                }
                let mut accumulated = num_one();
                for _ in 0..power {
                    accumulated = distribute(accumulated, base.clone())?;
                }
                return Ok(accumulated);
            }
            Ok(pow_normalized(base, exponent))
        }
        other => Ok(other.clone()),
    }
}

fn distribute(left: SymExpr, right: SymExpr) -> Result<SymExpr, CalcError> {
    match (left, right) {
        (SymExpr::Add(left_terms), SymExpr::Add(right_terms)) => {
            if left_terms.len().saturating_mul(right_terms.len()) > MAX_TERMS {
                return Err(unsupported("expansion has too many terms"));
            }
            let mut terms = Vec::with_capacity(left_terms.len() * right_terms.len());
            for left in &left_terms {
                for right in &right_terms {
                    terms.push(mul_normalized(vec![left.clone(), right.clone()]));
                }
            }
            Ok(add_normalized(terms))
        }
        (SymExpr::Add(terms), factor) | (factor, SymExpr::Add(terms)) => {
            if terms.len() > MAX_TERMS {
                return Err(unsupported("expansion has too many terms"));
            }
            Ok(add_normalized(
                terms
                    .into_iter()
                    .map(|term| mul_normalized(vec![term, factor.clone()]))
                    .collect(),
            ))
        }
        (left, right) => Ok(mul_normalized(vec![left, right])),
    }
}

type Poly = BTreeMap<u32, Rat>;

fn trim_poly(poly: &mut Poly) {
    while let Some(last) = poly.keys().next_back().copied() {
        if poly[&last].is_zero() {
            poly.remove(&last);
        } else {
            break;
        }
    }
}

fn poly_degree(poly: &Poly) -> Option<u32> {
    poly.keys().next_back().copied()
}

fn poly_eval(poly: &Poly, value: &Rat) -> Rat {
    let mut result = Rat::zero();
    for degree in poly.keys().rev() {
        result = result * value + &poly[degree];
    }
    result
}

fn poly_add(left: &Poly, right: &Poly) -> Poly {
    let mut output = left.clone();
    for (degree, coefficient) in right {
        *output.entry(*degree).or_insert_with(Rat::zero) += coefficient;
    }
    trim_poly(&mut output);
    output
}

fn poly_mul(left: &Poly, right: &Poly) -> Option<Poly> {
    let left_degree = poly_degree(left)?;
    let right_degree = poly_degree(right)?;
    if left_degree.saturating_add(right_degree) > MAX_POLY_DEGREE {
        return None;
    }
    let mut output: Poly = BTreeMap::new();
    for (left_degree, left_coefficient) in left {
        for (right_degree, right_coefficient) in right {
            *output
                .entry(left_degree + right_degree)
                .or_insert_with(Rat::zero) += left_coefficient * right_coefficient;
        }
    }
    trim_poly(&mut output);
    Some(output)
}

fn poly_pow(base: &Poly, exponent: u32) -> Option<Poly> {
    if exponent == 0 {
        return Some(BTreeMap::from([(0, Rat::one())]));
    }
    if exponent > 64 {
        return None;
    }
    let mut output = BTreeMap::from([(0, Rat::one())]);
    for _ in 0..exponent {
        output = poly_mul(&output, base)?;
    }
    Some(output)
}

fn collect_poly(expr: &SymExpr, variable: &str) -> Option<Poly> {
    match expr {
        SymExpr::Num(value) => Some(BTreeMap::from([(0, value.clone())])),
        SymExpr::Var(name) if name == variable => Some(BTreeMap::from([(1, Rat::one())])),
        SymExpr::Var(_) => None,
        SymExpr::Add(terms) => {
            let mut output = Poly::new();
            for term in terms {
                output = poly_add(&output, &collect_poly(term, variable)?);
            }
            Some(output)
        }
        SymExpr::Mul(factors) => {
            let mut output = BTreeMap::from([(0, Rat::one())]);
            for factor in factors {
                output = poly_mul(&output, &collect_poly(factor, variable)?)?;
            }
            Some(output)
        }
        SymExpr::Pow(base, exponent) => {
            let SymExpr::Num(value) = exponent.as_ref() else {
                return None;
            };
            if !value.is_integer()
                || value.is_negative()
                || value > &Rat::from_integer(BigInt::from(64))
            {
                return None;
            }
            poly_pow(&collect_poly(base, variable)?, value.to_integer().to_u32()?)
        }
        SymExpr::Fn(_, _) => None,
    }
}

fn poly_to_expr(poly: &Poly, variable: &str) -> SymExpr {
    let mut terms = Vec::new();
    for (degree, coefficient) in poly {
        if coefficient.is_zero() {
            continue;
        }
        let monomial = match degree {
            0 => num_one(),
            1 => var(variable),
            _ => pow(var(variable), integer(*degree)),
        };
        terms.push(mul(vec![rational(coefficient.clone()), monomial]));
    }
    add(terms)
}

fn root_factors(poly: &Poly, variable: &str) -> (Vec<SymExpr>, Poly, Rat) {
    let mut remaining = poly.clone();
    let mut factors = Vec::new();
    let mut scalar = Rat::one();

    while remaining.get(&0).is_some_and(|value| value.is_zero()) {
        factors.push(var(variable));
        let mut shifted = Poly::new();
        for (degree, coefficient) in &remaining {
            if *degree > 0 {
                shifted.insert(degree - 1, coefficient.clone());
            }
        }
        remaining = shifted;
        trim_poly(&mut remaining);
        if remaining.is_empty() {
            return (factors, remaining, scalar);
        }
    }

    let Some(degree) = poly_degree(&remaining) else {
        return (factors, remaining, scalar);
    };
    if degree < 1 {
        return (factors, remaining, scalar);
    }
    let constant = remaining.get(&0).cloned().unwrap_or_else(Rat::zero);
    let leading = remaining.get(&degree).cloned().unwrap_or_else(Rat::zero);
    let candidates = rational_candidates(&constant, &leading);
    for candidate in candidates {
        while poly_eval(&remaining, &candidate).is_zero() {
            let (quotient, remainder) = divide_linear(&remaining, &candidate);
            if !remainder.is_zero() {
                break;
            }
            let numerator = candidate.numer().clone();
            let denominator = candidate.denom().clone();
            factors.push(add(vec![
                mul(vec![integer(denominator.clone()), var(variable)]),
                integer(-numerator),
            ]));
            scalar /= Rat::from_integer(denominator);
            remaining = quotient;
            trim_poly(&mut remaining);
            if remaining.is_empty() || poly_degree(&remaining).is_none() {
                break;
            }
        }
    }
    (factors, remaining, scalar)
}

fn rational_candidates(constant: &Rat, leading: &Rat) -> BTreeSet<Rat> {
    let mut output = BTreeSet::new();
    if constant.is_zero() || leading.is_zero() {
        return output;
    }
    let numerators = integer_divisors(constant.numer());
    let denominators = integer_divisors(leading.numer());
    for numerator in numerators.iter().take(512) {
        for denominator in denominators.iter().take(512) {
            if denominator.is_zero() {
                continue;
            }
            let value = Rat::new(numerator.clone(), denominator.clone());
            output.insert(value.clone());
            output.insert(-value);
            if output.len() >= 4096 {
                return output;
            }
        }
    }
    output
}

fn integer_divisors(value: &BigInt) -> Vec<BigInt> {
    number::divisors(&value.abs())
}

fn divide_linear(poly: &Poly, root: &Rat) -> (Poly, Rat) {
    let Some(degree) = poly_degree(poly) else {
        return (Poly::new(), Rat::zero());
    };
    if degree == 0 {
        return (Poly::new(), poly.get(&0).cloned().unwrap_or_else(Rat::zero));
    }
    let coefficient = |degree: u32| poly.get(&degree).cloned().unwrap_or_else(Rat::zero);
    let mut quotient_coefficients = vec![Rat::zero(); degree as usize];
    quotient_coefficients[degree as usize - 1] = coefficient(degree);
    for index in (1..degree as usize).rev() {
        quotient_coefficients[index - 1] =
            coefficient(index as u32) + root * &quotient_coefficients[index];
    }
    let remainder = coefficient(0) + root * &quotient_coefficients[0];
    let mut quotient = Poly::new();
    for (index, value) in quotient_coefficients.into_iter().enumerate() {
        if !value.is_zero() {
            quotient.insert(index as u32, value);
        }
    }
    (quotient, remainder)
}

fn factor_poly(poly: &Poly, variable: &str) -> SymExpr {
    let mut working = poly.clone();
    trim_poly(&mut working);
    if working.is_empty() {
        return num_zero();
    }
    let mut denominator_lcm = BigInt::one();
    for coefficient in working.values() {
        denominator_lcm = denominator_lcm.lcm(coefficient.denom());
    }
    let mut integer_poly = Poly::new();
    for (degree, coefficient) in &working {
        let scaled = coefficient * Rat::from_integer(denominator_lcm.clone());
        integer_poly.insert(*degree, scaled);
    }
    let content = integer_poly
        .values()
        .fold(BigInt::zero(), |acc, coefficient| {
            acc.gcd(coefficient.numer())
        })
        .abs();
    let content = if content.is_zero() {
        BigInt::one()
    } else {
        content
    };
    let mut primitive = Poly::new();
    for (degree, coefficient) in &integer_poly {
        primitive.insert(
            *degree,
            Rat::new(coefficient.numer() / &content, BigInt::one()),
        );
    }
    let (mut factors, mut remaining, scalar) = root_factors(&primitive, variable);
    let mut coefficient = Rat::new(content, denominator_lcm) * scalar;
    if let Some(degree) = poly_degree(&remaining)
        && degree == 0
    {
        coefficient *= remaining.get(&0).cloned().unwrap_or_else(Rat::zero);
        remaining.clear();
    }
    if !coefficient.is_one() || factors.is_empty() && remaining.is_empty() {
        factors.insert(0, rational(coefficient));
    }
    if !remaining.is_empty() {
        factors.push(poly_to_expr(&remaining, variable));
    }
    if factors.len() == 1 {
        factors.pop().expect("one factor")
    } else {
        simplify(SymExpr::Mul(factors))
    }
}

pub fn factor(expr: &SymExpr, variable: &str) -> Result<SymExpr, CalcError> {
    let expanded = expand(expr)?;
    if let Some(poly) = collect_poly(&expanded, variable) {
        return Ok(factor_poly(&poly, variable));
    }
    Ok(factor_special(&expanded))
}

fn factor_special(expr: &SymExpr) -> SymExpr {
    match expr {
        SymExpr::Add(terms) if terms.len() == 2 => {
            let left = strip_sign(terms[0].clone());
            let right = strip_sign(terms[1].clone());
            let (positive, negative) = match (left, right) {
                ((false, a), (true, b)) => (a, b),
                ((true, b), (false, a)) => (a, b),
                _ => return expr.clone(),
            };
            if let (Some(first), Some(second)) = (square_base(&positive), square_base(&negative)) {
                return mul(vec![
                    add(vec![first.clone(), negate(second.clone())]),
                    add(vec![first, second]),
                ]);
            }
            expr.clone()
        }
        _ => expr.clone(),
    }
}

fn strip_sign(expr: SymExpr) -> (bool, SymExpr) {
    match expr {
        SymExpr::Num(value) if value.is_negative() => (true, rational(-value)),
        SymExpr::Mul(factors) if !factors.is_empty() => {
            if let SymExpr::Num(value) = &factors[0]
                && value.is_negative()
            {
                let mut rest = factors[1..].to_vec();
                let magnitude = -value.clone();
                if !magnitude.is_one() {
                    rest.insert(0, rational(magnitude));
                }
                return (true, mul_normalized(rest));
            }
            (false, SymExpr::Mul(factors))
        }
        other => (false, other),
    }
}

fn square_base(expr: &SymExpr) -> Option<SymExpr> {
    match expr {
        SymExpr::Pow(base, exponent) if matches!(exponent.as_ref(), SymExpr::Num(value) if value == &Rat::from_integer(BigInt::from(2))) => {
            Some((**base).clone())
        }
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SolveOutcome {
    All,
    None,
    Roots(Vec<SymExpr>),
    Partial(Vec<SymExpr>),
}

impl SolveOutcome {
    pub fn roots(&self) -> &[SymExpr] {
        match self {
            Self::Roots(roots) | Self::Partial(roots) => roots,
            _ => &[],
        }
    }
}

pub fn solve(input: &str, variable: &str) -> Result<SolveOutcome, CalcError> {
    let (left, right) = parse_equation(input)?;
    let equation = simplify(add(vec![left, negate(right)]));
    let expanded = expand(&equation)?;
    let poly = collect_poly(&expanded, variable).ok_or_else(|| {
        unsupported(format!(
            "solve supports polynomials in a single variable; '{variable}' is not one"
        ))
    })?;
    Ok(solve_poly(poly, variable))
}

fn solve_poly(mut poly: Poly, variable: &str) -> SolveOutcome {
    trim_poly(&mut poly);
    let Some(mut degree) = poly_degree(&poly) else {
        return SolveOutcome::All;
    };
    if degree == 0 {
        return if poly.get(&0).is_some_and(|value| value.is_zero()) {
            SolveOutcome::All
        } else {
            SolveOutcome::None
        };
    }
    if degree == 1 {
        let a = poly.get(&1).cloned().unwrap_or_else(Rat::zero);
        let b = poly.get(&0).cloned().unwrap_or_else(Rat::zero);
        return SolveOutcome::Roots(vec![simplify(mul(vec![
            rational(-b),
            pow(rational(a), integer(-1)),
        ]))]);
    }
    if degree == 2 {
        return SolveOutcome::Roots(quadratic_roots(&poly, variable));
    }

    let mut roots = Vec::new();
    // Re-run the root search on the reduced polynomial to collect roots.
    let mut working = poly.clone();
    while let Some(current_degree) = poly_degree(&working) {
        if current_degree <= 2 {
            break;
        }
        let constant = working.get(&0).cloned().unwrap_or_else(Rat::zero);
        let leading = working
            .get(&current_degree)
            .cloned()
            .unwrap_or_else(Rat::zero);
        let Some(candidate) = rational_candidates(&constant, &leading)
            .into_iter()
            .find(|candidate| poly_eval(&working, candidate).is_zero())
        else {
            break;
        };
        roots.push(rational(candidate.clone()));
        let (quotient, _) = divide_linear(&working, &candidate);
        working = quotient;
        trim_poly(&mut working);
    }
    degree = poly_degree(&working).unwrap_or(0);
    let complete = match degree {
        0 => true,
        1 => {
            let a = working.get(&1).cloned().unwrap_or_else(Rat::zero);
            let b = working.get(&0).cloned().unwrap_or_else(Rat::zero);
            roots.push(simplify(mul(vec![
                rational(-b),
                pow(rational(a), integer(-1)),
            ])));
            true
        }
        2 => {
            roots.extend(quadratic_roots(&working, variable));
            true
        }
        _ => false,
    };
    sort_roots(&mut roots);
    roots.dedup();
    if complete {
        SolveOutcome::Roots(roots)
    } else {
        SolveOutcome::Partial(roots)
    }
}

fn sort_roots(roots: &mut [SymExpr]) {
    roots.sort_by(|left, right| match (left, right) {
        (SymExpr::Num(a), SymExpr::Num(b)) => a.cmp(b),
        _ => split_sign(right)
            .0
            .cmp(&split_sign(left).0)
            .then_with(|| left.to_string().cmp(&right.to_string())),
    });
}

fn quadratic_roots(poly: &Poly, _variable: &str) -> Vec<SymExpr> {
    let a = poly.get(&2).cloned().unwrap_or_else(Rat::zero);
    let b = poly.get(&1).cloned().unwrap_or_else(Rat::zero);
    let c = poly.get(&0).cloned().unwrap_or_else(Rat::zero);
    let discriminant = &b * &b - Rat::from_integer(BigInt::from(4)) * &a * &c;
    if discriminant.is_negative() {
        return Vec::new();
    }
    let root = sqrt_expr(&discriminant);
    let denominator = pow(
        rational(Rat::from_integer(BigInt::from(2)) * &a),
        integer(-1),
    );
    let minus_b = rational(-b);
    if discriminant.is_zero() {
        return vec![simplify(mul(vec![minus_b, denominator]))];
    }
    let mut roots = vec![
        simplify(mul(vec![
            add(vec![minus_b.clone(), root.clone()]),
            denominator.clone(),
        ])),
        simplify(mul(vec![add(vec![minus_b, negate(root)]), denominator])),
    ];
    sort_roots(&mut roots);
    roots
}

fn sqrt_expr(value: &Rat) -> SymExpr {
    if let Some(root) = exact_sqrt(value) {
        return rational(root);
    }
    function(FnName::Sqrt, vec![rational(value.clone())])
}

pub fn differentiate(expr: &SymExpr, variable: &str) -> Result<SymExpr, CalcError> {
    let derivative = match expr {
        SymExpr::Num(_) => num_zero(),
        SymExpr::Var(name) => integer(i32::from(name == variable)),
        SymExpr::Add(terms) => add(terms
            .iter()
            .map(|term| differentiate(term, variable))
            .collect::<Result<Vec<_>, _>>()?),
        SymExpr::Mul(factors) => {
            let mut terms = Vec::new();
            for (index, _factor) in factors.iter().enumerate() {
                let mut product = Vec::new();
                for (other_index, other) in factors.iter().enumerate() {
                    if other_index == index {
                        product.push(differentiate(other, variable)?);
                    } else {
                        product.push(other.clone());
                    }
                }
                terms.push(mul(product));
            }
            add(terms)
        }
        SymExpr::Pow(base, exponent) => {
            if !contains_variable(exponent, variable) {
                mul(vec![
                    (**exponent).clone(),
                    pow(
                        (**base).clone(),
                        add(vec![(**exponent).clone(), integer(-1)]),
                    ),
                    differentiate(base, variable)?,
                ])
            } else {
                mul(vec![
                    expr.clone(),
                    add(vec![
                        mul(vec![
                            differentiate(exponent, variable)?,
                            function(FnName::Ln, vec![(**base).clone()]),
                        ]),
                        mul(vec![
                            (**exponent).clone(),
                            differentiate(base, variable)?,
                            pow((**base).clone(), integer(-1)),
                        ]),
                    ]),
                ])
            }
        }
        SymExpr::Fn(name, args) => {
            if args.len() != 1 {
                return Err(unsupported(format!(
                    "no symbolic derivative for {} with {} arguments",
                    name.name(),
                    args.len()
                )));
            }
            let inner = args[0].clone();
            let inner_derivative = differentiate(&inner, variable)?;
            match name {
                FnName::Sqrt => mul(vec![
                    inner_derivative,
                    pow(
                        mul(vec![integer(2), function(FnName::Sqrt, vec![inner])]),
                        integer(-1),
                    ),
                ]),
                FnName::Sin => mul(vec![function(FnName::Cos, vec![inner]), inner_derivative]),
                FnName::Cos => mul(vec![
                    integer(-1),
                    function(FnName::Sin, vec![inner]),
                    inner_derivative,
                ]),
                FnName::Tan => mul(vec![
                    inner_derivative,
                    pow(function(FnName::Cos, vec![inner]), integer(-2)),
                ]),
                FnName::Ln => mul(vec![inner_derivative, pow(inner, integer(-1))]),
                FnName::Exp => mul(vec![function(FnName::Exp, vec![inner]), inner_derivative]),
                FnName::Abs => {
                    return Err(unsupported("abs is not differentiable at zero"));
                }
            }
        }
    };
    Ok(simplify(derivative))
}

fn contains_variable(expr: &SymExpr, variable: &str) -> bool {
    match expr {
        SymExpr::Num(_) => false,
        SymExpr::Var(name) => name == variable,
        SymExpr::Add(terms) | SymExpr::Mul(terms) => {
            terms.iter().any(|term| contains_variable(term, variable))
        }
        SymExpr::Pow(base, exponent) => {
            contains_variable(base, variable) || contains_variable(exponent, variable)
        }
        SymExpr::Fn(_, args) => args.iter().any(|arg| contains_variable(arg, variable)),
    }
}

pub fn eval(expr: &SymExpr, variables: &BTreeMap<String, Rat>) -> Result<Rat, CalcError> {
    match expr {
        SymExpr::Num(value) => Ok(value.clone()),
        SymExpr::Var(name) => variables
            .get(name)
            .cloned()
            .ok_or_else(|| unsupported(format!("no value for variable '{name}'"))),
        SymExpr::Add(terms) => {
            let mut total = Rat::zero();
            for term in terms {
                total += eval(term, variables)?;
            }
            Ok(total)
        }
        SymExpr::Mul(factors) => {
            let mut total = Rat::one();
            for factor in factors {
                total *= eval(factor, variables)?;
            }
            Ok(total)
        }
        SymExpr::Pow(base, exponent) => {
            let base = eval(base, variables)?;
            let exponent = eval(exponent, variables)?;
            if exponent.is_integer() {
                let power = exponent
                    .to_integer()
                    .to_i32()
                    .ok_or_else(|| unsupported("exponent is too large to evaluate"))?;
                Ok(base.pow(power))
            } else {
                exact_rational_pow(&base, &exponent)
                    .ok_or_else(|| unsupported("non-exact exponent has no rational value"))
            }
        }
        SymExpr::Fn(name, args) => {
            if args.len() != 1 {
                return Err(unsupported("functions take one argument"));
            }
            let value = eval(&args[0], variables)?;
            match name {
                FnName::Sqrt => exact_sqrt(&value).ok_or_else(|| unsupported("sqrt is not exact")),
                FnName::Abs => Ok(value.abs()),
                _ => Err(unsupported(
                    "transcendental functions have no exact rational value",
                )),
            }
        }
    }
}

pub fn simplify_text(input: &str) -> Result<String, CalcError> {
    Ok(parse(input)?.to_string())
}

pub fn expand_text(input: &str) -> Result<String, CalcError> {
    Ok(expand(&parse(input)?)?.to_string())
}

pub fn factor_text(input: &str, variable: &str) -> Result<String, CalcError> {
    Ok(factor(&parse(input)?, variable)?.to_string())
}

pub fn diff_text(input: &str, variable: &str) -> Result<String, CalcError> {
    Ok(differentiate(&parse(input)?, variable)?.to_string())
}

fn term_degree(expr: &SymExpr) -> u32 {
    match expr {
        SymExpr::Var(_) => 1,
        SymExpr::Mul(factors) => factors
            .iter()
            .map(term_degree)
            .fold(0u32, |acc, degree| acc.saturating_add(degree)),
        SymExpr::Pow(base, exponent) => match exponent.as_ref() {
            SymExpr::Num(value) if value.is_integer() && !value.is_negative() => value
                .to_integer()
                .to_u32()
                .map_or(0, |power| term_degree(base).saturating_mul(power)),
            _ => 0,
        },
        SymExpr::Add(terms) => terms.iter().map(term_degree).max().unwrap_or(0),
        SymExpr::Num(_) | SymExpr::Fn(_, _) => 0,
    }
}

fn render(expr: &SymExpr, parent_precedence: u8) -> String {
    let (text, precedence) = match expr {
        SymExpr::Num(value) => (render_rat(value), 4),
        SymExpr::Var(name) => (name.clone(), 4),
        SymExpr::Add(terms) => {
            let mut ordered: Vec<&SymExpr> = terms.iter().collect();
            ordered.sort_by(|left, right| {
                term_degree(right)
                    .cmp(&term_degree(left))
                    .then_with(|| split_sign(left).0.cmp(&split_sign(right).0))
                    .then_with(|| left.cmp(right))
            });
            let mut text = String::new();
            for (index, term) in ordered.iter().enumerate() {
                let (negative, body) = split_sign(term);
                if index == 0 {
                    if negative {
                        text.push('-');
                    }
                } else if negative {
                    text.push_str(" - ");
                } else {
                    text.push_str(" + ");
                }
                text.push_str(&body);
            }
            (text, 1)
        }
        SymExpr::Mul(_factors) => {
            let (negative, body) = split_sign(expr);
            (if negative { format!("-{body}") } else { body }, 2)
        }
        SymExpr::Pow(base, exponent) => (format!("{}^{}", render(base, 4), render(exponent, 4)), 3),
        SymExpr::Fn(name, args) => (
            format!(
                "{}({})",
                name.name(),
                args.iter()
                    .map(|arg| render(arg, 0))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            4,
        ),
    };
    if precedence < parent_precedence {
        format!("({text})")
    } else {
        text
    }
}

fn split_sign(expr: &SymExpr) -> (bool, String) {
    match expr {
        SymExpr::Num(value) if value.is_negative() => (true, render_rat(&-value.clone())),
        SymExpr::Mul(factors) if !factors.is_empty() => {
            if let SymExpr::Num(value) = &factors[0]
                && value.is_negative()
            {
                let mut rest = factors[1..].to_vec();
                let magnitude = -value.clone();
                if !magnitude.is_one() {
                    rest.insert(0, rational(magnitude));
                }
                return (true, render_product(&rest));
            }
            (false, render_product(factors))
        }
        other => (false, render(other, 2)),
    }
}

fn render_product(factors: &[SymExpr]) -> String {
    factors
        .iter()
        .map(|factor| render(factor, 2))
        .collect::<Vec<_>>()
        .join("*")
}

fn render_rat(value: &Rat) -> String {
    if value.denom().is_one() {
        value.numer().to_string()
    } else {
        format!("{}/{}", value.numer(), value.denom())
    }
}

pub fn substitute(expr: &SymExpr, variable: &str, value: &Rat) -> SymExpr {
    match expr {
        SymExpr::Var(name) if name == variable => rational(value.clone()),
        SymExpr::Add(terms) => add(terms
            .iter()
            .map(|term| substitute(term, variable, value))
            .collect()),
        SymExpr::Mul(factors) => mul(factors
            .iter()
            .map(|factor| substitute(factor, variable, value))
            .collect()),
        SymExpr::Pow(base, exponent) => pow(
            substitute(base, variable, value),
            substitute(exponent, variable, value),
        ),
        SymExpr::Fn(name, args) => function(
            *name,
            args.iter()
                .map(|arg| substitute(arg, variable, value))
                .collect(),
        ),
        other => other.clone(),
    }
}
