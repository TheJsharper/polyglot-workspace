use basics::expressions::*;

#[test]
fn test_evaluate_expression() {
    evaluate_expression();
}

#[test]
fn test_discarded_expressions() {
    assert_eq!(discarded_expressions(), 5);
}

#[test]
fn test_block_expression() {
    assert_eq!(block_expression(), 155);
}

#[test]
fn test_semicolon_block_expression() {
    let f = semicolon_block_expression();
    assert_eq!(f(), 10);
}

#[test]
fn test_get_operation() {
    let op = get_operation();
    assert_eq!(op(3), 6);
}

#[test]
fn test_make_multiplier() {
    let multiplier = make_multiplier(3);
    assert_eq!(multiplier(4), 12);
}

#[test]
fn test_get_closure_operation() {
    let op = get_closure_operation();
    assert_eq!(op(3), 6);
}

#[test]
fn test_make_stored_multiplier() {
    let multiplier = make_stored_multiplier(3);
    assert_eq!(multiplier(4), 12);
}
