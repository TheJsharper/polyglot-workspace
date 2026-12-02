use std::convert::From;
pub struct Number {
    pub value: i32,
}


impl From<i32> for Number {
    fn from(value: i32) -> Self {
        Number { value }
    }
}


pub fn get_number_from_i32(value: i32) -> Number {
    Number::from(value)
}

pub fn get_number_from_string(value: &str) -> Number {
    let parsed_value = value.parse::<i32>().unwrap_or(0);
    Number::from(parsed_value)
}

pub fn get_number_from_option(value: Option<i32>) -> Number {
    let parsed_value = value.unwrap_or(0);
    Number::from(parsed_value)
}
pub fn get_number_from_result(value: Result<i32, &str>) -> Number {
    let parsed_value = value.unwrap_or(0);
    Number::from(parsed_value)
}

pub fn get_number_from_bool(value: bool) -> Number {
    let parsed_value = if value { 1 } else { 0 };
    Number::from(parsed_value)
}

pub fn get_number_from_f64(value: f64) -> Number {
    let parsed_value = value as i32;
    Number::from(parsed_value)
}

pub fn get_number_from_char(value: char) -> Number {
    let parsed_value = value as i32;
    Number::from(parsed_value)
}

pub fn get_number_from_u32(value: u32) -> Number {
    let parsed_value = value as i32;
    Number::from(parsed_value)
}
pub fn get_number_from_i64(value: i64) -> Number {
    let parsed_value = value as i32;
    Number::from(parsed_value)
}
pub fn get_number_from_u64(value: u64) -> Number {
    let parsed_value = value as i32;
    Number::from(parsed_value)
}
pub fn get_number_from_isize(value: isize) -> Number {
    let parsed_value = value as i32;
    Number::from(parsed_value)
}

pub fn get_number_from_usize(value: usize) -> Number {
    let parsed_value = value as i32;
    Number::from(parsed_value)
}

pub fn get_number_from_f32(value: f32) -> Number {
    let parsed_value = value as i32;
    Number::from(parsed_value)
}