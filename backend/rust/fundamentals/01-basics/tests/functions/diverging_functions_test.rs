use basics::functions::diverging_functions::*;

#[test]
#[should_panic(expected = "This function never returns!")]
fn test_diverging_function() {
    using_diverging_function();
}

#[test]
#[should_panic(expected = "This function also never returns!")]
fn test_another_diverging_function() {
    using_another_diverging_function();
}

#[test]
#[should_panic(expected = "This function never returns either!")]
fn test_foo() {
    using_foo();
}

#[test]
fn test_require_positive_returns_positive_value() {
    assert_eq!(require_positive(7), 7);
}

#[test]
#[should_panic(expected = "value must be positive")]
fn test_require_positive_panics_for_zero() {
    require_positive(0);
}

#[test]
#[should_panic(expected = "value must be positive")]
fn test_require_positive_panics_for_negative_value() {
    require_positive(-3);
}

#[test]
fn test_unwrap_required_returns_present_value() {
    assert_eq!(unwrap_required(Some("tutorial")), "tutorial");
}

#[test]
#[should_panic(expected = "required value is missing")]
fn test_unwrap_required_panics_for_missing_value() {
    let value: Option<&str> = None;
    unwrap_required(value);
}
