use basics::types::*;

#[test]
fn test_get_number_from_i32() {
    let num = get_number_from_i32(42);
    assert_eq!(num.value, 42);
}

#[test]
fn test_get_number_from_u32() {
    let num = get_number_from_u32(42);
    assert_eq!(num.value, 42);
}
#[test]
fn test_get_number_from_i64() {
    let num = get_number_from_i64(42);
    assert_eq!(num.value, 42);
}
#[test]
fn test_get_number_from_u64() {
    let num = get_number_from_u64(42);
    assert_eq!(num.value, 42);
}
#[test]
fn test_get_number_from_isize() {
    let num = get_number_from_isize(42);
    assert_eq!(num.value, 42);
}
#[test]
fn test_get_number_from_usize() {
    let num = get_number_from_usize(42);
    assert_eq!(num.value, 42);
}
#[test]
fn test_get_number_from_f32() {
    let num = get_number_from_f32(42.0);
    assert_eq!(num.value, 42);
}
#[test]
fn test_get_number_from_f64() {
    let num = get_number_from_f64(42.0);
    assert_eq!(num.value, 42);
}
#[test]
fn test_get_number_from_char() {
    let num = get_number_from_char('A');
    assert_eq!(num.value, 65);
}
#[test]
fn test_get_number_from_bool() {
    let num = get_number_from_bool(true);
    assert_eq!(num.value, 1);
    let num = get_number_from_bool(false);
    assert_eq!(num.value, 0);
}
#[test]
fn test_get_number_from_string() {
    let num = get_number_from_string("42");
    assert_eq!(num.value, 42);
}
#[test]
fn test_get_number_from_option() {
    let num = get_number_from_option(Some(42));
    assert_eq!(num.value, 42);
    let num = get_number_from_option(None);
    assert_eq!(num.value, 0);
}
#[test]
fn test_get_number_from_result() {
    let num = get_number_from_result(Ok(42));
    assert_eq!(num.value, 42);
    let num = get_number_from_result(Err("error"));
    assert_eq!(num.value, 0);
}
#[test]
fn test_get_number_from_from_i32() {
    let num = get_number_from_i32(42);
    assert_eq!(num.value, 42);
}
