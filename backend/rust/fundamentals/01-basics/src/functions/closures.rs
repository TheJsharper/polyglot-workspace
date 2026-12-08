pub fn example_closure(offset: i32) -> impl Fn(i32) -> i32 {
    move |value: i32| value + offset
}

pub fn get_multiplier_closure(multiplier: i32) -> impl Fn(i32) -> i32 {
    move |value: i32| value * multiplier
}
pub fn get_subtractor_closure(subtractor: i32) -> impl Fn(i32) -> i32 {
    move |value: i32| value - subtractor
}

pub fn get_divider_closure(divider: i32) -> impl Fn(i32) -> i32 {
    move |value: i32| value / divider
}

pub fn get_modulo_closure(modulo: i32) -> impl Fn(i32) -> i32 {
    move |value: i32| value % modulo
}

pub fn get_power_closure(exponent: i32) -> impl Fn(i32) -> i32 {
    move |value: i32| value.pow(exponent as u32)
}
