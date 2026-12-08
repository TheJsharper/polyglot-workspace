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
