use basics::types::*;

#[test]
fn test_get_casted_value() {
    let actual = get_casted_value();
    let expect = 42;
    assert_eq!(actual, expect);
    assert_eq!(std::mem::size_of::<i32>(), 4);
    assert_eq!(std::mem::size_of_val(&actual), 4);
}

#[test]
fn test_get_casted_value_from_int() {
    let actual = get_casted_value_from_int();
    let expect = 42.0;
    assert_eq!(actual, expect);
    assert_eq!(std::mem::size_of::<f64>(), 8);
    assert_eq!(std::mem::size_of_val(&actual), 8);
}

#[test]
fn test_get_casted_value_from_u8() {
    let actual = get_casted_value_from_u8();
    let expect = 42;
    assert_eq!(actual, expect);
    assert_eq!(std::mem::size_of::<i32>(), 4);
    assert_eq!(std::mem::size_of_val(&actual), 4);
}

#[test]
fn test_get_casted_value_from_i16() {
    let actual = get_casted_value_from_i16();
    let expect = 42;
    assert_eq!(actual, expect);
    assert_eq!(std::mem::size_of::<i32>(), 4);
    assert_eq!(std::mem::size_of_val(&actual), 4);
}

#[test]
fn test_get_casted_value_from_i32() {
    let actual = get_casted_value_from_i32();
    let expect = 42;
    assert_eq!(actual, expect);
    assert_eq!(std::mem::size_of::<i64>(), 8);
    assert_eq!(std::mem::size_of_val(&actual), 8);
}

#[test]
fn test_get_casted_value_from_i64() {
    let actual = get_casted_value_from_i64();
    let expect = 42;
    assert_eq!(actual, expect);
    assert_eq!(std::mem::size_of::<i32>(), 4);
    assert_eq!(std::mem::size_of_val(&actual), 4);
}

#[test]
fn test_get_casted_value_from_u32() {
    let actual = get_casted_value_from_u32();
    let expect = 42;
    assert_eq!(actual, expect);
    assert_eq!(std::mem::size_of::<i64>(), 8);
    assert_eq!(std::mem::size_of_val(&actual), 8);
}

#[test]
fn test_get_casted_value_from_u64() {
    let actual = get_casted_value_from_u64();
    let expect = 42;
    assert_eq!(actual, expect);
    assert_eq!(std::mem::size_of::<i64>(), 8);
    assert_eq!(std::mem::size_of_val(&actual), 8);
}

#[test]
fn test_get_casted_value_from_f32() {
    let actual = get_casted_value_from_f32();
    let expect = 42.0;
    assert_eq!(actual, expect);
    assert_eq!(std::mem::size_of::<f64>(), 8);
    assert_eq!(std::mem::size_of_val(&actual), 8);
}

#[test]
fn test_get_casted_value_from_f64() {
    let actual = get_casted_value_from_f64();
    let expect = 42.0;
    assert_eq!(actual, expect);
    assert_eq!(std::mem::size_of::<f32>(), 4);
    assert_eq!(std::mem::size_of_val(&actual), 4);
}

#[test]
fn test_get_casted_value_from_u8_to_f64() {
    let actual = get_casted_value_from_u8_to_f64();
    let expect = 42.0;
    assert_eq!(actual, expect);
    assert_eq!(std::mem::size_of::<f64>(), 8);
    assert_eq!(std::mem::size_of_val(&actual), 8);
}

#[test]
fn test_get_casted_value_from_u16_to_f64() {
    let actual = get_casted_value_from_u16_to_f64();
    let expect = 42.0;
    assert_eq!(actual, expect);
    assert_eq!(std::mem::size_of::<f64>(), 8);
    assert_eq!(std::mem::size_of_val(&actual), 8);
}

#[test]
fn test_get_casted_value_from_u32_to_f64() {
    let actual = get_casted_value_from_u32_to_f64();
    let expect = 42.0;
    assert_eq!(actual, expect);
    assert_eq!(std::mem::size_of::<f64>(), 8);
    assert_eq!(std::mem::size_of_val(&actual), 8);
}

#[test]
fn test_get_casted_value_from_u64_to_f64() {
    let actual = get_casted_value_from_u64_to_f64();
    let expect = 42.0;
    assert_eq!(actual, expect);
    assert_eq!(std::mem::size_of::<f64>(), 8);
    assert_eq!(std::mem::size_of_val(&actual), 8);
}
