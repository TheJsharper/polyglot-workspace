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

pub fn get_negator_closure() -> impl Fn(i32) -> i32 {
    move |value: i32| -value
}

pub fn get_longer_closure(value: i32) -> impl Fn(i32) -> i32 {
    move |other: i32| if other > value { other } else { value }
}

pub fn get_shorter_closure(value: i32) -> impl Fn(i32) -> i32 {
    move |other: i32| if other < value { other } else { value }
}

pub fn get_closure_annotated(outer_var: i32) -> impl Fn(i32) -> i32 {
    let closure_annotated = move |i: i32| -> i32 { i + outer_var };
    closure_annotated
}

pub fn get_closure_unannotated(outer_var: i32) -> impl Fn(i32) -> i32 {
    let closure_unannotated = move |i: i32| i + outer_var;
    closure_unannotated
}
pub fn get_closure_move(outer_var: i32) -> impl Fn(i32) -> i32 {
    let closure_move = move |i: i32| i + outer_var;
    closure_move
}

pub fn get_closure_inferred(outer_var: i32) -> impl Fn(i32) -> i32 {
    let closure_inferred = move |i| i + outer_var;
    closure_inferred
}

pub fn get_closure_multi_param(outer_var: i32) -> impl Fn(i32, i32) -> i32 {
    let closure_multi_param = move |i: i32, j: i32| i + j + outer_var;
    closure_multi_param
}

pub fn get_closure_multi_param_move(outer_var: i32) -> impl Fn(i32, i32) -> i32 {
    let closure_multi_param_move = move |i: i32, j: i32| i + j + outer_var;
    closure_multi_param_move
}
