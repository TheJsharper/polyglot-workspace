use basics::functions::closures_type_anonymity::*;

#[test]
fn test_generic_function_accepts_different_closure_types() {
    let add = |value: i32| value + 1;
    let multiply_by_three = |value: i32| value * 3;

    assert_eq!(transform(4, add), 5);
    assert_eq!(transform(4, multiply_by_three), 12);
}

#[test]
fn test_apply_once_accepts_closure_that_consumes_a_value() {
    let message = String::from("consumed once");
    let receiver = std::rc::Rc::new(std::cell::RefCell::new(None));
    let receiver_for_closure = std::rc::Rc::clone(&receiver);

    apply_once(move || {
        *receiver_for_closure.borrow_mut() = Some(message);
    });

    assert_eq!(receiver.borrow().as_deref(), Some("consumed once"));
}

#[test]
fn test_apply_twice_accepts_mutating_closure() {
    let mut calls = 0;

    let result = apply_twice(2, |value| {
        calls += 1;
        value + calls
    });

    assert_eq!(result, 5);
    assert_eq!(calls, 2);
}

#[test]
fn test_repeat_accepts_reusable_fn_closure() {
    let prefix = String::from("Rust");

    let messages = repeat(3, || format!("{prefix} closure"));

    assert_eq!(
        messages,
        vec!["Rust closure", "Rust closure", "Rust closure"]
    );
}

#[test]
fn test_collect_updates_accepts_fn_mut_closure() {
    let mut increment = 0;

    let updates = collect_updates(1, 4, |value| {
        increment += 1;
        value + increment
    });

    assert_eq!(updates, vec![2, 4, 7, 11]);
    assert_eq!(increment, 4);
}

#[test]
fn test_consume_once_accepts_fn_once_closure() {
    let owned = String::from("moved into result");

    let result = consume_once(move || owned);

    assert_eq!(result, "moved into result");
}
