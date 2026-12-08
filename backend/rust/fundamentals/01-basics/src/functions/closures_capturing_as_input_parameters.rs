pub fn apply_closure_to_value<F>(value: i32, closure: F) -> i32
where
    F: Fn(i32) -> i32,
{
    closure(value)
}

pub fn apply<F, R>(f: F) -> R
where
    F: FnOnce() -> R,
{
    f()
}

pub fn apply_to_3<F>(f: F) -> i32
where
    F: Fn(i32) -> i32,
{
    f(3)
}

pub fn create_diary_entry(greeting: &str, mut farewell: String) -> (String, String) {
    let diary = || {
        let greeting_message = format!("I said {greeting}.");

        farewell.push_str("!!!");
        let farewell_message = format!("Then I screamed {farewell}.");

        std::mem::drop(farewell);
        (greeting_message, farewell_message)
    };

    apply(diary)
}

pub fn count_matching<F>(values: &[i32], predicate: F) -> usize
where
    F: Fn(i32) -> bool,
{
    values
        .iter()
        .filter(|value| predicate(**value))
        .count()
}

pub fn apply_three_times<F>(initial_value: i32, mut f: F) -> i32
where
    F: FnMut(i32) -> i32,
{
    let first = f(initial_value);
    let second = f(first);
    f(second)
}

pub fn apply_four_times<F>(initial_value: i32, mut f: F) -> i32
where
    F: FnMut(i32) -> i32,
{
    let first = f(initial_value);
    let second = f(first);
    let third = f(second);
    f(third)
}

pub fn apply_five_times<F>(initial_value: i32, mut f: F) -> i32
where
    F: FnMut(i32) -> i32,
{
    let first = f(initial_value);
    let second = f(first);
    let third = f(second);
    let fourth = f(third);
    f(fourth)
}