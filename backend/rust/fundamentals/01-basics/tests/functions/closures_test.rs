use basics::functions::*;

#[test]
fn test_example_closure() {
    let closure = example_closure(1);
    assert_eq!(closure(-1), 0);
    assert_eq!(closure(0), 1);
    assert_eq!(closure(10), 11);
}

#[test]
fn test_get_multiplier_closure() {
    let closure = get_multiplier_closure(2);
    assert_eq!(closure(-1), -2);
    assert_eq!(closure(3), 6);
    assert_eq!(closure(4), 8);
}

#[test]
fn test_get_subtractor_closure() {
    let closure = get_subtractor_closure(2);
    assert_eq!(closure(-1), -3);
    assert_eq!(closure(5), 3);
    assert_eq!(closure(10), 8);
}

#[test]
fn test_get_divider_closure() {
    let closure = get_divider_closure(2);
    assert_eq!(closure(-1), 0);
    assert_eq!(closure(4), 2);
    assert_eq!(closure(10), 5);
}

#[test]
fn test_get_modulo_closure() {
    let closure = get_modulo_closure(3);
    assert_eq!(closure(-1), -1);
    assert_eq!(closure(4), 1);
    assert_eq!(closure(10), 1);
}

#[test]
fn test_get_power_closure() {
    let closure = get_power_closure(2);
    assert_eq!(closure(-1), 1);
    assert_eq!(closure(3), 9);
    assert_eq!(closure(4), 16);
}

#[test]
fn test_get_negator_closure() {
    let closure = get_negator_closure();
    assert_eq!(closure(-1), 1);
    assert_eq!(closure(3), -3);
    assert_eq!(closure(0), 0);
}

#[test]
fn test_get_longer_closure() {
    let closure = get_longer_closure(5);
    assert_eq!(closure(3), 5);
    assert_eq!(closure(7), 7);
    assert_eq!(closure(5), 5);
}

#[test]
fn test_get_shorter_closure() {
    let closure = get_shorter_closure(5);
    assert_eq!(closure(3), 3);
    assert_eq!(closure(7), 5);
    assert_eq!(closure(5), 5);
}

#[test]
fn test_get_closure_annotated() {
    let closure = get_closure_annotated(5);
    assert_eq!(closure(3), 8);
    assert_eq!(closure(7), 12);
    assert_eq!(closure(5), 10);
}

#[test]
fn test_get_closure_unannotated() {
    let closure = get_closure_unannotated(5);
    assert_eq!(closure(3), 8);
    assert_eq!(closure(7), 12);
    assert_eq!(closure(5), 10);
}

#[test]
fn test_get_closure_move() {
    let closure = get_closure_move(5);
    assert_eq!(closure(3), 8);
    assert_eq!(closure(7), 12);
    assert_eq!(closure(5), 10);
}

#[test]
fn test_get_closure_inferred() {
    let closure = get_closure_inferred(5);
    assert_eq!(closure(3), 8);
    assert_eq!(closure(7), 12);
    assert_eq!(closure(5), 10);
}

#[test]
fn test_get_closure_multi_param() {
    let closure = get_closure_multi_param(5);
    assert_eq!(closure(3, 2), 10);
    assert_eq!(closure(7, 1), 13);
    assert_eq!(closure(5, 0), 10);
}

#[test]
fn test_get_closure_multi_param_move() {
    let closure = get_closure_multi_param_move(5);
    assert_eq!(closure(3, 2), 10);
    assert_eq!(closure(7, 1), 13);
    assert_eq!(closure(5, 0), 10);
}
