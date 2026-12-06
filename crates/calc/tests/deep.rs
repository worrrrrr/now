use now_calc::{CalcEngine, evaluate};

fn display(expr: &str) -> String {
    evaluate(expr).expect(expr).display
}

#[test]
fn variables_and_ans_survive_between_evaluations() {
    let mut engine = CalcEngine::new();
    assert_eq!(engine.eval("x = 5").unwrap().display, "5");
    assert_eq!(engine.eval("x * 2").unwrap().display, "10");
    assert_eq!(engine.eval("ans + 1").unwrap().display, "11");
    assert_eq!(engine.variable("x"), Some(rust_decimal::Decimal::from(5)));
    assert_eq!(display("pi"), "3.1415926535897932384626433833");
}

#[test]
fn advanced_math_functions_are_deterministic() {
    assert_eq!(display("sin(30)"), "0.5");
    assert_eq!(display("cos(60)"), "0.5");
    assert_eq!(display("factorial(5)"), "120");
    assert_eq!(display("gcd(12, 18)"), "6");
    assert_eq!(display("lcm(4, 6)"), "12");
    assert_eq!(display("clamp(15, 1, 10)"), "10");
    assert_eq!(display("sum(1, 2, 3)"), "6");
    assert_eq!(display("avg(2, 4, 6)"), "4");
    assert_eq!(display("product(2, 3, 4)"), "24");
    assert_eq!(display("sign(-3)"), "-1");
    assert_eq!(display("trunc(2.9)"), "2");
    assert_eq!(display("frac(2.25)"), "0.25");
    assert_eq!(display("hypot(3, 4)"), "5");
    assert_eq!(display("root(27, 3)"), "3");
    assert_eq!(display("log(8, 2)"), "3");
}

#[test]
fn finance_helpers_cover_vat_interest_and_percent_of() {
    assert_eq!(display("vat(100)"), "107");
    assert_eq!(display("vat(100, 10)"), "110");
    assert_eq!(display("compound(1000, 10, 2)"), "1210");
    assert_eq!(display("simple_interest(1000, 10, 2)"), "200");
    assert_eq!(display("percent_of(25, 200)"), "12.5");
}

#[test]
fn unknown_variable_is_a_typed_error() {
    let error = evaluate("missing + 1").unwrap_err();
    assert_eq!(error.kind_code(), "unknown_variable");
}
