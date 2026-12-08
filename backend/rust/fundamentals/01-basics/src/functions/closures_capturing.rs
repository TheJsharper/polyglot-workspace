pub fn get_capturing_closure(outer_var: i32) -> impl Fn(i32) -> i32 {
    let closure = move |i: i32| i + outer_var;
    closure
}

pub fn get_capturing_closure_multi_param(outer_var: i32) -> impl Fn(i32, i32) -> i32 {
    let closure = move |i: i32, j: i32| i + j + outer_var;
    closure
}

pub fn get_capturing_from_param(color: String) -> impl Fn() -> String {
    let closure = move || color.clone();
    closure
}
pub fn get_capturing_from_param_ref(color: &String) -> impl Fn() -> String {
    let color: String = color.clone();
    let closure = move || color.clone();
    closure
}
pub fn get_capturing_from_param_ref_multi(color: &String) -> impl Fn() -> String {
    let color: String = color.clone();
    let closure = move || color.clone();
    closure
}

pub fn get_capturing_from_param_ref_multi_move(color: &String) -> impl Fn() -> String {
    let color: String = format!("{}", color);
    let closure = move || color.clone();
    closure
}

pub fn get_capturing_from_param_reborrow(color: &String) -> impl Fn() -> String {
    let color: String = color.clone();
    let closure = move || color.clone();
    closure
}

pub fn get_capturing_from_param_mut_count(count: &mut i32) -> impl Fn() -> String {
    let count: i32 = *count;
    let closure = move || format!("{}", count);
    closure
}
pub fn get_capturing_from_param_mut_count_ref(count: &mut i32) -> impl Fn() -> String {
    let count: i32 = *count + 1;

    let closure = move || format!("{}", count);
    closure
}

pub fn get_capturing_from_param_mut_count_ref_multi(count: &mut i32) -> impl Fn() -> String {
    let count: i32 = *count + 2;
    let closure = move || format!("{}", count);
    closure
}

pub fn get_capturing_from_param_mut_count_ref_multi_move(
    count: &mut i32,
) -> impl Fn() -> String {
    let count: i32 = *count + 2;
    move || format!("{}", count)
}

pub fn get_mutable_counter_closure(count: &mut i32) -> impl FnMut() -> i32 + '_ {
    || {
        *count += 1;
        *count
    }
}

pub fn get_consuming_closure(value: Box<i32>) -> impl FnOnce() -> Box<i32> {
    move || value
}

pub fn get_contains_closure(haystack: Vec<i32>) -> impl Fn(&i32) -> bool {
    move |needle| haystack.contains(needle)
}
