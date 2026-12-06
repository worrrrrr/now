use now_calc::evaluate;

#[test]
fn unclosed_parenthesis_reports_a_span_at_the_opening_token() {
    let err = evaluate("(1 + 2").expect_err("unclosed parenthesis must fail");
    assert_eq!(err.kind_code(), "unclosed_parenthesis");
    assert_eq!(err.span().start, 0);
    assert!(err.span().end >= 1);
}

#[test]
fn division_by_zero_is_a_typed_error_not_a_panic() {
    let err = evaluate("1 / 0").expect_err("division by zero must fail");
    assert_eq!(err.kind_code(), "division_by_zero");
}

#[test]
fn unexpected_character_carries_its_byte_offset() {
    let err = evaluate("2 + @").expect_err("unknown character must fail");
    assert_eq!(err.kind_code(), "unexpected_character");
    assert_eq!(err.span().start, 4);
}

#[test]
fn empty_input_is_rejected() {
    let err = evaluate("   ").expect_err("empty input must fail");
    assert_eq!(err.kind_code(), "unexpected_end");
}
