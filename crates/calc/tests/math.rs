use now_calc::{CalcEngine, derivative, math, solve};
use rust_decimal::Decimal;

fn value_at(expression: &str, variable: &str, x: &str) -> Decimal {
    let mut engine = CalcEngine::new();
    engine.set_variable(variable, x.parse().unwrap());
    engine.eval(expression).unwrap().value
}

#[test]
fn implicit_multiplication_accepts_23x_and_4x() {
    assert_eq!(value_at("23x+100", "x", "17"), Decimal::from(491));
    assert_eq!(value_at("4x", "x", "3"), Decimal::from(12));
    assert_eq!(value_at("x^2+2x+1", "x", "3"), Decimal::from(16));
}

#[test]
fn linear_equation_returns_the_correct_root_and_zero_residual() {
    let solutions = solve("23x+100=491", "x", -50.0, 50.0, 2000).unwrap();
    assert_eq!(solutions.roots.len(), 1);
    assert!((solutions.roots[0] - 17.0).abs() < 1e-9);
    assert!(solutions.residuals[0].abs() < 1e-9);
}

#[test]
fn transcendental_equation_finds_every_real_root_in_the_interval() {
    let solutions = solve("3^x = x^9", "x", 0.0, 30.0, 4000).unwrap();
    assert_eq!(solutions.roots.len(), 2);
    assert!(solutions.residuals.iter().all(|value| value.abs() < 1e-8));
    for root in &solutions.roots {
        let residual = value_at("3^x - x^9", "x", &root.to_string());
        assert!(residual.abs() < Decimal::new(1, 6), "residual {residual}");
    }
}

#[test]
fn symbolic_derivative_of_x_cubed_matches_numeric_value() {
    let expression = derivative("x^3", "x").unwrap();
    assert_eq!(value_at(&expression, "x", "2"), Decimal::from(12));
    assert_eq!(value_at(&expression, "x", "10"), Decimal::from(300));
}

#[test]
fn diff_equation_returns_the_derivative_and_its_roots() {
    let outcome = math("diff x^3=4x", "x", -10.0, 10.0, 2000).unwrap();
    assert_eq!(outcome.kind, "derivative_solve");
    assert_eq!(outcome.derivative.as_deref(), Some("3*x^2"));
    assert_eq!(outcome.roots.len(), 2);
    assert!(outcome.residuals.iter().all(|value| value.abs() < 1e-8));
}

#[test]
fn math_auto_detects_evaluate_solve_and_differentiate() {
    let evaluated = math("23*17+100", "x", -10.0, 10.0, 200).unwrap();
    assert_eq!(evaluated.kind, "evaluate");
    assert_eq!(evaluated.value.as_deref(), Some("491"));

    let solved = math("3^x=x^9", "x", 0.0, 30.0, 4000).unwrap();
    assert_eq!(solved.kind, "solve");

    let differentiated = math("diff sin(x)", "x", -1.0, 1.0, 50).unwrap();
    assert_eq!(differentiated.kind, "derivative");
    assert!(differentiated.derivative.unwrap().contains("cos"));
}
