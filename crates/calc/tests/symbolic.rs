use std::collections::BTreeSet;

use now_calc::number;
use now_calc::symbolic::{self, SolveOutcome};
use num_bigint::BigInt;

fn text(input: &str) -> String {
    symbolic::simplify_text(input).expect("parse")
}

fn roots(input: &str, variable: &str) -> BTreeSet<String> {
    match symbolic::solve(input, variable).expect("solve") {
        SolveOutcome::Roots(roots) | SolveOutcome::Partial(roots) => {
            roots.iter().map(ToString::to_string).collect()
        }
        other => panic!("expected roots, got {other:?}"),
    }
}

fn round_trip(input: &str, variable: &str) {
    let original = symbolic::expand(&symbolic::parse(input).unwrap()).unwrap();
    let factored = symbolic::factor(&symbolic::parse(input).unwrap(), variable).unwrap();
    let rebuilt = symbolic::expand(&factored).unwrap();
    assert_eq!(
        rebuilt, original,
        "factor did not preserve {input}: {factored}"
    );
}

#[test]
fn expand_distributes_and_collects() {
    assert_eq!(text("(x + 1)^2"), "(x + 1)^2");
    assert_eq!(text("(x + 1)^3"), "(x + 1)^3");
    assert_eq!(
        symbolic::expand_text("(x + 1)^3").unwrap(),
        "x^3 + 3*x^2 + 3*x + 1"
    );
    assert_eq!(
        symbolic::expand_text("(x + y)*(x - y)").unwrap(),
        "x^2 - y^2"
    );
}

#[test]
fn simplify_collects_like_terms_and_ratios() {
    assert_eq!(text("2*x + 3*x"), "5*x");
    assert_eq!(text("x*x^2"), "x^3");
    assert_eq!(text("x/x"), "1");
    assert_eq!(text("1/2 + 1/3"), "5/6");
    assert_eq!(text("(x + 1) - (x + 1)"), "0");
}

#[test]
fn factor_restores_the_polynomial() {
    assert_eq!(
        symbolic::factor_text("x^3 - 6*x^2 + 11*x - 6", "x").unwrap(),
        "(x - 3)*(x - 2)*(x - 1)"
    );
    round_trip("x^3 - 6*x^2 + 11*x - 6", "x");
    round_trip("12*x^2 - 7*x + 1", "x");
    round_trip("x^4 - 5*x^2 + 4", "x");
    round_trip("2*x^3 + 6*x^2 + 6*x + 2", "x");
    assert_eq!(
        symbolic::factor_text("x^2 - y^2", "x").unwrap(),
        "(x + y)*(x - y)"
    );
}

#[test]
fn solve_returns_exact_real_roots() {
    assert_eq!(
        roots("x^2 - 5*x + 6 = 0", "x"),
        BTreeSet::from(["2".to_string(), "3".to_string()])
    );
    assert_eq!(roots("2*x + 3 = 7", "x"), BTreeSet::from(["2".to_string()]));
    assert_eq!(
        roots("x^3 - 6*x^2 + 11*x - 6 = 0", "x"),
        BTreeSet::from(["1".to_string(), "2".to_string(), "3".to_string()])
    );
    let irrational = roots("x^2 - 2 = 0", "x");
    assert_eq!(
        irrational,
        BTreeSet::from(["sqrt(2)".to_string(), "-sqrt(2)".to_string()])
    );
}

#[test]
fn derivative_stays_symbolic() {
    assert_eq!(
        symbolic::diff_text("x^3 + sin(x)", "x").unwrap(),
        "3*x^2 + cos(x)"
    );
    assert_eq!(
        symbolic::diff_text("(x + 1)^4", "x").unwrap(),
        "4*(x + 1)^3"
    );
}

#[test]
fn big_integer_algebra_is_exact() {
    assert_eq!(text("2^100"), "1267650600228229401496703205376");
    assert_eq!(
        number::binomial(100, 50).to_string(),
        "100891344545564193334812497256"
    );
    assert_eq!(number::factorial(20).to_string(), "2432902008176640000");
}

#[test]
fn number_theory_is_exact() {
    let n = BigInt::from(360);
    let factors = number::factor_integer(&n);
    assert_eq!(number::render_factors(&factors), "2^3 * 3^2 * 5");
    assert_eq!(
        number::mod_pow(&BigInt::from(2), &BigInt::from(100), &BigInt::from(1000)).unwrap(),
        BigInt::from(376)
    );
    assert_eq!(number::totient(&BigInt::from(36)), BigInt::from(12));
    assert_eq!(number::divisors(&BigInt::from(36)).len(), 9);
    assert!(number::is_prime(&BigInt::from(1_000_000_007)));
    assert!(!number::is_prime(&BigInt::from(1_000_000_009u64 * 3)));
}

#[test]
fn olympiad_style_identities_hold() {
    // 2^10 + 2^10 = 2^11 (exact powers of two beyond the decimal range).
    assert_eq!(text("2^10 + 2^10"), "2048");
    // x^3 + y^3 = (x + y)(x^2 - x*y + y^2) is checked by expansion.
    let identity = symbolic::expand_text("(x + y)*(x^2 - x*y + y^2)").unwrap();
    assert_eq!(identity, symbolic::expand_text("x^3 + y^3").unwrap());
    // 7^100 mod 13 has a short exact cycle.
    assert_eq!(
        number::mod_pow(&BigInt::from(7), &BigInt::from(100), &BigInt::from(13)).unwrap(),
        BigInt::from(9)
    );
}
