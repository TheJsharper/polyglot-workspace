use basics::functions::closures_output_as_functions::*;

#[test]
fn test_create_reusable_closure() {
    let closure = create_reusable_closure(String::from("Hello from closure!"));

    assert_eq!(closure(), "Hello from closure!");
    assert_eq!(closure(), "Hello from closure!");
}

#[test]
fn test_create_counter_closure() {
    let mut next = create_counter_closure(4);

    assert_eq!(next(), 5);
    assert_eq!(next(), 6);
    assert_eq!(next(), 7);
}

#[test]
fn test_create_consuming_closure() {
    let consume = create_consuming_closure(String::from("Hello from FnOnce closure!"));

    assert_eq!(consume(), "Hello from FnOnce closure!");
}

#[test]
fn test_create_fn_returns_reusable_trait_message() {
    let f = create_fn();

    assert_eq!(f(), "This is a: Fn");
    assert_eq!(f(), "This is a: Fn");
}

#[test]
fn test_create_fnmut_returns_mutable_trait_message() {
    let mut f = create_fnmut();

    assert_eq!(f(), "This is a: FnMut");
}

#[test]
fn test_create_fnonce_returns_consuming_trait_message() {
    let f = create_fnonce();

    assert_eq!(f(), "This is a: FnOnce");
}

#[test]
fn test_create_message_formatter() {
    let format_message = create_message_formatter(String::from("Rust"), ':');

    assert_eq!(format_message("closures"), "Rust:closures");
    assert_eq!(format_message("traits"), "Rust:traits");
}

#[test]
fn test_create_accumulator_closure() {
    let mut accumulate = create_accumulator_closure(10, 1);

    assert_eq!(accumulate(2), 13);
    assert_eq!(accumulate(3), 17);
    assert_eq!(accumulate(-1), 17);
}

#[test]
fn test_create_resource_consumer() {
    let consume = create_resource_consumer(Box::new([1, 2, 3]));

    assert_eq!(consume(2), (12, vec![1, 2, 3]));
}
