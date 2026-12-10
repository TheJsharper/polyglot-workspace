pub fn create_reusable_closure(message: String) -> impl Fn() -> String {
    move || message.clone()
}

pub fn create_counter_closure(initial: i32) -> impl FnMut() -> i32 {
    let mut count = initial;

    move || {
        count += 1;
        count
    }
}

pub fn create_consuming_closure(message: String) -> impl FnOnce() -> String {
    move || message
}

pub fn create_fn() -> impl Fn() -> String {
    let text = String::from("Fn");
    move || format!("This is a: {text}")
}

pub fn create_fnmut() -> impl FnMut() -> String {
    let text = String::from("FnMut");
    move || format!("This is a: {text}")
}

pub fn create_fnonce() -> impl FnOnce() -> String {
    let text = String::from("FnOnce");
    move || format!("This is a: {text}")
}

pub fn create_message_formatter(prefix: String, separator: char) -> impl Fn(&str) -> String {
    move |subject| format!("{prefix}{separator}{subject}")
}

pub fn create_accumulator_closure(initial: i32, step: i32) -> impl FnMut(i32) -> i32 {
    let mut total = initial;

    move |value| {
        total += value + step;
        total
    }
}

pub fn create_resource_consumer(resource: Box<[i32]>) -> impl FnOnce(i32) -> (i32, Vec<i32>) {
    move |multiplier| {
        let values = resource.into_vec();
        let sum = values.iter().sum::<i32>() * multiplier;
        (sum, values)
    }
}
