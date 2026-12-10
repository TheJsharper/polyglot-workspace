use basics::functions::closures_capturing_as_input_parameters::*;

#[test]
fn test_apply_closure_to_value() {
    let result = apply_closure_to_value(5, |x| x + 1);
    assert_eq!(result, 6);
}

#[test]
fn test_apply_calls_fn_once_closure() {
    let message = String::from("closure consumed");
    let result = apply(move || message);

    assert_eq!(result, "closure consumed");
}

#[test]
fn test_apply_to_3_with_non_capturing_closure() {
    assert_eq!(apply_to_3(|value| value * 2), 6);
}

#[test]
fn test_apply_to_3_with_capturing_closure() {
    let offset = 7;

    assert_eq!(apply_to_3(|value| value + offset), 10);
}

#[test]
fn test_create_diary_entry() {
    let greeting = "hello";
    let farewell = String::from("goodbye");

    let (greeting_message, farewell_message) = create_diary_entry(greeting, farewell);

    assert_eq!(greeting_message, "I said hello.");
    assert_eq!(farewell_message, "Then I screamed goodbye!!!.");
}

#[test]
fn test_count_matching_with_capturing_predicate() {
    let minimum = 3;
    let values = [1, 3, 5, 7];

    let count = count_matching(&values, |value| value >= minimum);

    assert_eq!(count, 3);
}

#[test]
fn test_apply_three_times_with_fn_mut_closure() {
    let mut calls = 0;

    let result = apply_three_times(1, |value| {
        calls += 1;
        value + calls
    });

    assert_eq!(result, 7);
    assert_eq!(calls, 3);
}

#[test]
fn test_apply_four_times_with_fn_mut_closure() {
    let mut calls = 0;

    let result = apply_four_times(1, |value| {
        calls += 1;
        value + calls
    });

    assert_eq!(result, 11);
    assert_eq!(calls, 4);
}

#[test]
fn test_apply_five_times_with_fn_mut_closure() {
    let mut calls = 0;

    let result = apply_five_times(1, |value| {
        calls += 1;
        value + calls
    });

    assert_eq!(result, 16);
    assert_eq!(calls, 5);
}
