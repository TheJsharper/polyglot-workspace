use super::Number;

pub fn into_i32(number: Number) -> i32 {
    number.value
}

pub fn into_number(value: i32) -> Number {
    value.into()
}

pub fn into_number_from_i32(value: i32) -> Number {
    value.into()
}

pub fn into_number_from_i64(value: i64) -> Number {
    (value as i32).into()
}

pub fn into_number_from_u32(value: u32) -> Number {
    (value as i32).into()
}

pub fn into_number_from_u64(value: u64) -> Number {
    (value as i32).into()
}

pub fn into_number_from_isize(value: isize) -> Number {
    (value as i32).into()
}

pub fn into_number_from_usize(value: usize) -> Number {
    (value as i32).into()
}

pub fn into_number_from_f32(value: f32) -> Number {
    (value as i32).into()
}

pub fn into_number_from_f64(value: f64) -> Number {
    (value as i32).into()
}

pub fn into_number_from_bool(value: bool) -> Number {
    (if value { 1 } else { 0 }).into()
}

pub fn into_number_from_char(value: char) -> Number {
    (value as i32).into()
}
