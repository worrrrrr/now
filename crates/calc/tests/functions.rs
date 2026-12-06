use now_calc::evaluate;

fn display(expr: &str) -> String {
    evaluate(expr).expect(expr).display
}

#[test]
fn postfix_percent_divides_by_one_hundred_and_modulo_uses_remainder() {
    assert_eq!(display("50%"), "0.5");
    assert_eq!(display("10 % 3"), "1");
    assert_eq!(display("200 + 10%"), "220");
    assert_eq!(display("200 - 10%"), "180");
}

#[test]
fn numeric_functions_evaluate_deterministically() {
    assert_eq!(display("sqrt(9)"), "3");
    assert_eq!(display("round(2.555, 2)"), "2.56");
    assert_eq!(display("min(3, 5) + max(1, 2)"), "5");
    assert_eq!(display("2 ^ 10"), "1024");
    assert_eq!(display("abs(-7)"), "7");
    assert_eq!(display("floor(2.9) + ceil(2.1)"), "5");
}

#[test]
fn unknown_function_is_a_typed_error() {
    let err = evaluate("nope(1)").expect_err("unknown function must fail");
    assert_eq!(err.kind_code(), "unknown_function");
    assert!(err.span().start <= err.span().end);
}
