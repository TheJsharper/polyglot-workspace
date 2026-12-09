use basics::functions::closures_input_as_functions::*;

#[test]
fn test_call_me() {
    let message = String::from("Hello from closure!");

    let result = call_me(move || message);

    assert_eq!(result, "Hello from closure!");
}

#[test]
fn test_call_me_with_function() {
    fn my_function() -> &'static str {
        "I'm a function!"
    }

    assert_eq!(call_me(my_function), "I'm a function!");
}

#[test]
fn test_call_twice_with_capturing_closure() {
    let message = String::from("repeatable");

    let results = call_twice(|| message.clone());

    assert_eq!(
        results,
        (
            String::from("repeatable"),
            String::from("repeatable")
        )
    );
}

#[test]
fn test_apply_function_with_function_item() {
    fn square(value: i32) -> i32 {
        value * value
    }

    assert_eq!(apply_function(6, square), 36);
}

#[test]
fn test_apply_function_with_closure() {
    let offset = 4;

    assert_eq!(apply_function(6, |value| value + offset), 10);
}