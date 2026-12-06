//! Exact integer arithmetic: factorisation, primality, modular powers.

use std::collections::BTreeMap;
use std::str::FromStr;

use num_bigint::{BigInt, Sign};
use num_integer::Integer;
use num_traits::{One, Signed, ToPrimitive, Zero};

use crate::error::{CalcError, CalcErrorKind, Span};

pub fn parse_int(input: &str) -> Result<BigInt, CalcError> {
    BigInt::from_str(input.trim()).map_err(|_| {
        CalcError::new(
            CalcErrorKind::UnexpectedCharacter,
            format!("'{input}' is not an integer"),
            Span::new(0, input.len()),
        )
    })
}

pub fn factorial(n: u32) -> BigInt {
    (2..=n).fold(BigInt::one(), |acc, value| acc * BigInt::from(value))
}

pub fn binomial(n: u32, k: u32) -> BigInt {
    if k > n {
        return BigInt::zero();
    }
    let k = k.min(n - k);
    (0..k).fold(BigInt::one(), |acc, index| {
        acc * BigInt::from(n - index) / BigInt::from(index + 1)
    })
}

pub fn gcd(a: &BigInt, b: &BigInt) -> BigInt {
    a.gcd(b)
}

pub fn lcm(a: &BigInt, b: &BigInt) -> BigInt {
    if a.is_zero() || b.is_zero() {
        return BigInt::zero();
    }
    (a / a.gcd(b) * b).abs()
}

pub fn mod_pow(base: &BigInt, exponent: &BigInt, modulus: &BigInt) -> Result<BigInt, CalcError> {
    if modulus.is_zero() {
        return Err(CalcError::new(
            CalcErrorKind::DivisionByZero,
            "cannot take a remainder by zero",
            Span::new(0, 0),
        ));
    }
    if exponent.is_negative() {
        let inverse = mod_inverse(base, modulus).ok_or_else(|| {
            CalcError::new(
                CalcErrorKind::DomainError,
                "base has no modular inverse for a negative exponent",
                Span::new(0, 0),
            )
        })?;
        let positive = -exponent;
        return Ok(positive.modpow(&inverse, modulus));
    }
    Ok(base.modpow(exponent, modulus))
}

pub fn mod_inverse(value: &BigInt, modulus: &BigInt) -> Option<BigInt> {
    let mut t = BigInt::zero();
    let mut new_t = BigInt::one();
    let mut r = modulus.clone();
    let mut new_r = value.mod_floor(modulus);
    while !new_r.is_zero() {
        let quotient = &r / &new_r;
        let next_t = t - &quotient * &new_t;
        t = new_t;
        new_t = next_t;
        let next_r = r - quotient * &new_r;
        r = new_r;
        new_r = next_r;
    }
    if r > BigInt::one() {
        return None;
    }
    if t.is_negative() {
        t += modulus;
    }
    Some(t)
}

/// Deterministic Miller-Rabin. The base set is exact below 3.3e24 and a
/// fixed-base probable-prime test above it.
pub fn is_prime(n: &BigInt) -> bool {
    if n < &BigInt::from(2) {
        return false;
    }
    for small in [2u32, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        let p = BigInt::from(small);
        if n == &p {
            return true;
        }
        if n % &p == BigInt::zero() {
            return false;
        }
    }
    let one = BigInt::one();
    let n_minus_one = n - &one;
    let mut d = n_minus_one.clone();
    let mut s = 0u32;
    while d.is_even() {
        d /= 2;
        s += 1;
    }
    let bases = [
        2u32, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53,
    ];
    'base: for base in bases {
        let a = BigInt::from(base);
        if a >= n_minus_one {
            continue;
        }
        let mut x = a.modpow(&d, n);
        if x == one || x == n_minus_one {
            continue;
        }
        for _ in 1..s {
            x = x.modpow(&BigInt::from(2), n);
            if x == n_minus_one {
                continue 'base;
            }
        }
        return false;
    }
    true
}

/// Prime factorisation. Exact small factors first, then deterministic Pollard
/// rho with a fixed polynomial sequence.
pub fn factor_integer(n: &BigInt) -> BTreeMap<BigInt, u32> {
    let mut factors = BTreeMap::new();
    let mut value = n.abs();
    if value < BigInt::from(2) {
        return factors;
    }
    for small in trial_primes() {
        let prime = BigInt::from(small);
        while (&value % &prime).is_zero() {
            *factors.entry(prime.clone()).or_insert(0) += 1;
            value /= &prime;
        }
        if value.is_one() {
            return factors;
        }
    }
    factor_big(&value, &mut factors);
    factors
}

fn trial_primes() -> Vec<u32> {
    let mut primes = Vec::new();
    let mut candidate = 2u32;
    while candidate <= 100_000 {
        if primes.iter().all(|prime| !candidate.is_multiple_of(*prime)) {
            primes.push(candidate);
        }
        candidate += if candidate == 2 { 1 } else { 2 };
    }
    primes
}

fn factor_big(value: &BigInt, factors: &mut BTreeMap<BigInt, u32>) {
    if value.is_one() {
        return;
    }
    if is_prime(value) {
        *factors.entry(value.clone()).or_insert(0) += 1;
        return;
    }
    let divisor = pollard_rho(value).unwrap_or_else(|| value.clone());
    if divisor == *value {
        *factors.entry(value.clone()).or_insert(0) += 1;
        return;
    }
    factor_big(&divisor, factors);
    factor_big(&(value / divisor), factors);
}

fn pollard_rho(n: &BigInt) -> Option<BigInt> {
    if n.is_even() {
        return Some(BigInt::from(2));
    }
    for constant in 1..64u32 {
        let c = BigInt::from(constant);
        let mut x = BigInt::from(2u32);
        let mut y = BigInt::from(2u32);
        let mut divisor = BigInt::one();
        let mut steps = 0u32;
        while divisor.is_one() && steps < 200_000 {
            x = (x.modpow(&BigInt::from(2), n) + &c) % n;
            y = (y.modpow(&BigInt::from(2), n) + &c) % n;
            y = (y.modpow(&BigInt::from(2), n) + &c) % n;
            divisor = (x.clone() - y.clone()).abs().gcd(n);
            steps += 1;
        }
        if !divisor.is_one() && divisor != *n {
            return Some(divisor);
        }
    }
    None
}

pub fn totient(n: &BigInt) -> BigInt {
    let mut result = n.abs();
    for (prime, _) in factor_integer(n) {
        result = result / &prime * (&prime - BigInt::one());
    }
    result
}

pub fn divisors(n: &BigInt) -> Vec<BigInt> {
    let mut output = vec![BigInt::one()];
    for (prime, power) in factor_integer(n) {
        let mut expanded = Vec::new();
        for divisor in &output {
            let mut current = divisor.clone();
            for _ in 0..=power {
                expanded.push(current.clone());
                current *= &prime;
            }
        }
        output = expanded;
    }
    output.sort();
    output.dedup();
    output
}

pub fn render_factors(factors: &BTreeMap<BigInt, u32>) -> String {
    if factors.is_empty() {
        return "1".to_string();
    }
    factors
        .iter()
        .map(|(prime, power)| {
            if *power == 1 {
                prime.to_string()
            } else {
                format!("{prime}^{power}")
            }
        })
        .collect::<Vec<_>>()
        .join(" * ")
}

pub fn to_u32_checked(value: &BigInt) -> Option<u32> {
    if value.sign() == Sign::Minus {
        return None;
    }
    value.to_u32()
}
