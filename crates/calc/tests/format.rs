use now_calc::evaluate;

#[test]
fn formatting_trims_trailing_zeros_and_never_uses_exponent_notation() {
    assert_eq!(evaluate("1.2300").unwrap().display, "1.23");
    assert_eq!(
        evaluate("1000000 * 1000000").unwrap().display,
        "1000000000000"
    );
    assert_eq!(evaluate("-0").unwrap().display, "0");
}

#[test]
fn long_quotients_keep_full_decimal_precision_without_exponents() {
    let out = evaluate("1 / 3").unwrap();
    assert!(out.display.starts_with("0.3333"));
    assert!(!out.display.contains('e') && !out.display.contains('E'));
}
