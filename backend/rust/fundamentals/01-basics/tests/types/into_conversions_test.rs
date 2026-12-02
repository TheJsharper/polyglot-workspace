use basics::types::*;

#[test]
fn test_into_number_from_i32() {
    let value = 42;
    let number = into_number_from_i32(value);
    assert_eq!(into_i32(number), value);
}

#[test]
fn test_into_number_from_i64() {
    let value: i64 = 42;
    let number = into_number_from_i64(value);
    assert_eq!(into_i32(number), value as i32);
}

#[test]
fn test_into_number_from_u32() {
    let value: u32 = 42;
    let number = into_number_from_u32(value);
    assert_eq!(into_i32(number), value as i32);
}

#[test]
fn test_into_number_from_u64() {
    let value: u64 = 42;
    let number = into_number_from_u64(value);
    assert_eq!(into_i32(number), value as i32);
}

#[test]
fn test_into_number_from_isize() {
    let value: isize = 42;
    let number = into_number_from_isize(value);
    assert_eq!(into_i32(number), value as i32);
}

#[test]
fn test_into_number_from_usize() {
    let value: usize = 42;
    let number = into_number_from_usize(value);
    assert_eq!(into_i32(number), value as i32);
}

#[test]
fn test_into_number_from_f32() {
    let value: f32 = 42.0;
    let number = into_number_from_f32(value);
    assert_eq!(into_i32(number), value as i32);
}

#[test]
fn test_into_number_from_f64() {
    let value: f64 = 42.0;
    let number = into_number_from_f64(value);
    assert_eq!(into_i32(number), value as i32);
}

#[test]
fn test_into_number_from_bool() {
    let value = true;
    let number = into_number_from_bool(value);
    assert_eq!(into_i32(number), 1);
    let value = false;
    let number = into_number_from_bool(value);
    assert_eq!(into_i32(number), 0);
}

#[test]
fn test_into_number_from_char() {
    let value = 'A';
    let number = into_number_from_char(value);
    assert_eq!(into_i32(number), value as i32);
}
