use now_calc::evaluate;

#[test]
fn decimal_addition_has_no_binary_floating_point_drift() {
    let out = evaluate("0.1 + 0.2").expect("expression evaluates");
    assert_eq!(out.display, "0.3");
    assert_eq!(out.value.to_string(), "0.3");
}

#[test]
fn integer_division_reports_the_documented_decimal_quotient() {
    let out = evaluate("1 / 4").expect("expression evaluates");
    assert_eq!(out.display, "0.25");
}
