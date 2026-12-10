use basics::types::*;

#[test]
fn test_get_complex_from_f64() {
    let complex = get_complex_from_f64(3.5);
    assert_eq!(complex.real, 3.5);
    assert_eq!(complex.imag, 0.0);
}

#[test]
fn test_get_complex_from_i32() {
    let complex = get_complex_from_i32(3);
    assert_eq!(complex.real, 3.0);
    assert_eq!(complex.imag, 0.0);
}

#[test]
fn test_get_complex_from_u32() {
    let complex = get_complex_from_u32(3);
    assert_eq!(complex.real, 3.0);
    assert_eq!(complex.imag, 0.0);
}

#[test]
fn test_get_complex_from_i64() {
    let complex = get_complex_from_i64(3);
    assert_eq!(complex.real, 3.0);
    assert_eq!(complex.imag, 0.0);
}

#[test]
fn test_get_complex_from_u64() {
    let complex = get_complex_from_u64(3);
    assert_eq!(complex.real, 3.0);
    assert_eq!(complex.imag, 0.0);
}

#[test]
fn test_get_complex_from_isize() {
    let complex = get_complex_from_isize(3);
    assert_eq!(complex.real, 3.0);
    assert_eq!(complex.imag, 0.0);
}

#[test]
fn test_get_complex_from_usize() {
    let complex = get_complex_from_usize(3);
    assert_eq!(complex.real, 3.0);
    assert_eq!(complex.imag, 0.0);
}

#[test]
fn test_get_complex_from_f32() {
    let complex = get_complex_from_f32(3.5);
    assert_eq!(complex.real, 3.5);
    assert_eq!(complex.imag, 0.0);
}

#[test]
fn test_get_complex_from_char() {
    let complex = get_complex_from_char('A');
    assert_eq!(complex.real, 65.0);
    assert_eq!(complex.imag, 0.0);
}

#[test]
fn test_get_complex_from_bool() {
    let complex = get_complex_from_bool(true);
    assert_eq!(complex.real, 1.0);
    assert_eq!(complex.imag, 0.0);
}

#[test]
fn test_get_complex_from_string() {
    let complex = get_complex_from_string("3.5");
    assert_eq!(complex.real, 3.5);
    assert_eq!(complex.imag, 0.0);
}

#[test]
fn test_get_complex_from_option() {
    let complex = get_complex_from_option(Some(3.5));
    assert_eq!(complex.real, 3.5);
    assert_eq!(complex.imag, 0.0);
}

#[test]
fn test_get_complex_from_result() {
    let complex = get_complex_from_result(Ok::<f64, &str>(3.5));
    assert_eq!(complex.real, 3.5);
    assert_eq!(complex.imag, 0.0);
}

#[test]
fn test_get_complex_from_tuple() {
    let complex = get_complex_from_tuple((3.5, 4.5));
    assert_eq!(complex.real, 3.5);
    assert_eq!(complex.imag, 4.5);
}
