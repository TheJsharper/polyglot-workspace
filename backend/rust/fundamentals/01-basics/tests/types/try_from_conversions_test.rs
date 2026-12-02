use basics::types::*;

#[test]
fn test_try_into_even_number() {
    assert!(try_into_even_number(2).is_ok());
    assert!(try_into_even_number(3).is_err());
}

#[test]
fn test_try_into_even_number_from_u32() {
    assert!(try_into_even_number_from_u32(2).is_ok());
    assert!(try_into_even_number_from_u32(3).is_err());
}

#[test]
fn test_try_into_even_number_from_i64() {
    assert!(try_into_even_number_from_i64(2).is_ok());
    assert!(try_into_even_number_from_i64(3).is_err());
}

#[test]
fn test_try_into_even_number_from_usize() {
    assert!(try_into_even_number_from_usize(2).is_ok());
    assert!(try_into_even_number_from_usize(3).is_err());
}

#[test]
fn test_try_into_even_number_from_isize() {
    assert!(try_into_even_number_from_isize(2).is_ok());
    assert!(try_into_even_number_from_isize(3).is_err());
}

#[test]
fn test_try_into_even_number_from_u64() {
    assert!(try_into_even_number_from_u64(2).is_ok());
    assert!(try_into_even_number_from_u64(3).is_err());
}

#[test]
fn test_try_into_even_number_from_i128() {
    assert!(try_into_even_number_from_i128(2).is_ok());
    assert!(try_into_even_number_from_i128(3).is_err());
}

#[test]
fn test_try_into_even_number_from_u128() {
    assert!(try_into_even_number_from_u128(2).is_ok());
    assert!(try_into_even_number_from_u128(3).is_err());
}

#[test]
fn test_try_into_even_number_from_i16() {
    assert!(try_into_even_number_from_i16(2).is_ok());
    assert!(try_into_even_number_from_i16(3).is_err());
}

#[test]
fn test_try_into_even_number_from_u16() {
    assert!(try_into_even_number_from_u16(2).is_ok());
    assert!(try_into_even_number_from_u16(3).is_err());
}

#[test]
fn test_try_into_even_number_from_i8() {
    assert!(try_into_even_number_from_i8(2).is_ok());
    assert!(try_into_even_number_from_i8(3).is_err());
}

#[test]
fn test_try_into_even_number_from_u8() {
    assert!(try_into_even_number_from_u8(2).is_ok());
    assert!(try_into_even_number_from_u8(3).is_err());
}
