use basics::control_flows::match_expressions::*;

#[test]
fn test_day_and_month_names() {
    let days = [
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
        "Sunday",
    ];

    for (index, expected) in days.iter().enumerate() {
        assert_eq!(get_day_name(index as u8 + 1), *expected);
    }
    assert_eq!(get_day_name(0), "Invalid day");
    assert_eq!(get_day_name(8), "Invalid day");

    let months = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];

    for (index, expected) in months.iter().enumerate() {
        assert_eq!(get_month_name(index as u8 + 1), *expected);
    }
    assert_eq!(get_month_name(0), "Invalid month");
    assert_eq!(get_month_name(13), "Invalid month");
}

#[test]
fn test_prime_helpers() {
    let expected = [2, 2, 3, 5, 5, 7, 7, 11, 11, 11];

    for (index, result) in expected.iter().enumerate() {
        assert_eq!(get_first_prime_of(index as u32 + 1), *result);
    }
    assert_eq!(get_first_prime_of(0), 2);
    assert_eq!(get_first_prime_of(11), 2);

    for number in [2, 3, 5, 7, 11] {
        assert!(is_prime(number));
    }
    for number in [0, 1, 4, 6, 8, 12] {
        assert!(!is_prime(number));
    }

    for number in [4, 6, 8, 9, 10] {
        assert!(is_composite(number));
    }
    for number in [0, 1, 2, 7, 11] {
        assert!(!is_composite(number));
    }
}

#[test]
fn test_describe_triple_patterns() {
    assert_eq!(
        describe_triple((0, 7, 8)),
        "First is `0`, `y` is 7, and `z` is 8"
    );
    assert_eq!(
        describe_triple((1, 7, 8)),
        "First is `1` and the rest doesn't matter"
    );
    assert_eq!(
        describe_triple((4, 7, 2)),
        "last is `2` and the rest doesn't matter"
    );
    assert_eq!(
        describe_triple((3, 7, 4)),
        "First is `3`, last is `4`, and the rest doesn't matter"
    );
    assert_eq!(
        describe_triple((5, 7, 8)),
        "It doesn't matter what they are"
    );
}

#[test]
fn test_describe_array_patterns() {
    assert_eq!(
        describe_array([0, 2, 3]),
        "array[0] = 0, array[1] = 2, array[2] = 3"
    );
    assert_eq!(
        describe_array([1, 2, 3]),
        "array[0] = 1, array[2] = 3 and array[1] was ignored"
    );
    assert_eq!(
        describe_array([-1, 2, 3]),
        "array[0] = -1, array[1] = 2 and all the other ones were ignored"
    );
    assert_eq!(
        describe_array([3, 2, 7]),
        "array[0] = 3, array[1] = 2 and the other elements were [7]"
    );
    assert_eq!(
        describe_array([4, 5, 6]),
        "array[0] = 4, middle = [5], array[2] = 6"
    );
}

#[test]
fn test_describe_color_variants() {
    assert_eq!(describe_color(Color::Red), "The color is Red!");
    assert_eq!(describe_color(Color::Blue), "The color is Blue!");
    assert_eq!(describe_color(Color::Green), "The color is Green!");
    assert_eq!(
        describe_color(Color::RGB(10, 20, 30)),
        "Red: 10, green: 20, and blue: 30!"
    );
    assert_eq!(
        describe_color(Color::HSV(10, 20, 30)),
        "Hue: 10, saturation: 20, value: 30!"
    );
    assert_eq!(
        describe_color(Color::HSL(10, 20, 30)),
        "Hue: 10, saturation: 20, lightness: 30!"
    );
    assert_eq!(
        describe_color(Color::CMY(10, 20, 30)),
        "Cyan: 10, magenta: 20, yellow: 30!"
    );
    assert_eq!(
        describe_color(Color::CMYK(10, 20, 30, 40)),
        "Cyan: 10, magenta: 20, yellow: 30, key (black): 40!"
    );
}

#[test]
fn test_matching_references() {
    assert_eq!(example_matching_references(&4), (4, 4, 5, 16));
}

#[test]
fn test_matching_structs() {
    assert_eq!(
        example_matching_structs(Foo { x: (1, 2), y: 3 }),
        "First of x is 1, b = 2, y = 3; Outside: x0 = (1, 2), y0 = 3; Nested: x = (1, 2), y = 3"
    );
    assert_eq!(
        example_matching_structs(Foo { x: (4, 5), y: 2 }),
        "y is 2, i = (4, 5); Outside: x0 = (4, 5), y0 = 2; Nested: x = (4, 5), y = 2"
    );
    assert_eq!(
        example_matching_structs(Foo { x: (4, 5), y: 6 }),
        "y = 6, we don't care about x; Outside: x0 = (4, 5), y0 = 6; Nested: x = (4, 5), y = 6"
    );
}

#[test]
fn test_matching_guards() {
    assert_eq!(
        example_matching_guards(Temperature::Celsius(35)),
        "35C is above 30 Celsius"
    );
    assert_eq!(
        example_matching_guards(Temperature::Celsius(30)),
        "30C is equal to or below 30 Celsius"
    );
    assert_eq!(
        example_matching_guards(Temperature::Fahrenheit(90)),
        "90F is above 86 Fahrenheit"
    );
    assert_eq!(
        example_matching_guards(Temperature::Fahrenheit(86)),
        "86F is equal to or below 86 Fahrenheit"
    );
}

#[test]
fn test_guarded_u8() {
    assert_eq!(describe_guarded_u8(0), "Zero");
    assert_eq!(describe_guarded_u8(1), "Greater than zero");
    assert_eq!(describe_guarded_u8(u8::MAX), "Greater than zero");
}

#[test]
fn test_age_bindings() {
    assert_eq!(
        describe_age(0),
        "I haven't celebrated my first birthday yet"
    );
    assert_eq!(describe_age(1), "A notable age was matched: 1");
    assert_eq!(describe_age(7), "A notable age was matched: 7");
    assert_eq!(describe_age(10), "I'm a child of age 10");
    assert_eq!(describe_age(13), "A notable age was matched: 13");
    assert_eq!(describe_age(15), "A notable age was matched: 15");
    assert_eq!(describe_age(18), "I'm a teen of age 18");
    assert_eq!(describe_age(30), "I'm an old person of age 30");
}

#[test]
fn test_option_number_binding() {
    assert_eq!(describe_some_number(Some(42)), "The Answer: 42!");
    assert_eq!(describe_some_number(Some(7)), "Not interesting... 7");
    assert_eq!(describe_some_number(None), "No number provided");
}

#[test]
fn test_optional_number_if_let() {
    assert_eq!(
        describe_optional_number(Some(42)),
        Some("This is a really long string and `42`".to_string())
    );
    assert_eq!(describe_optional_number(None), None);
}

#[test]
fn test_if_let_number() {
    assert_eq!(
        describe_if_let_number(Some(42)),
        Some("Matched 42!".to_string())
    );
    assert_eq!(describe_if_let_number(None), None);
}

#[test]
fn test_if_let_with_else() {
    assert_eq!(describe_if_let_with_else(Some(42)), "Matched 42!");
    assert_eq!(
        describe_if_let_with_else(None),
        "Didn't match a number. Let's go with a letter!"
    );
}

#[test]
fn test_if_let_chain() {
    assert_eq!(describe_if_let_chain(Some(42), false), "Matched 42!");
    assert_eq!(
        describe_if_let_chain(None, true),
        "Didn't match a number. Let's go with a letter!"
    );
    assert_eq!(
        describe_if_let_chain(None, false),
        "I don't like letters. Let's go with an emoticon :)!"
    );
}

#[test]
fn test_if_let_enum() {
    assert_eq!(
        describe_if_let_enum(FooVariant::Bar),
        Some("value is Foo::Bar".to_string())
    );
    assert_eq!(
        describe_if_let_enum(FooVariant::Qux(100)),
        Some("value is Foo::Qux(100) and is one hundred".to_string())
    );
    assert_eq!(
        describe_if_let_enum(FooVariant::Qux(42)),
        Some("value is Foo::Qux(42)".to_string())
    );
    assert_eq!(describe_if_let_enum(FooVariant::Baz), None);
}

#[test]
fn test_if_let_unit_enum() {
    assert_eq!(
        describe_if_let_unit_enum(FooVariant::Bar),
        Some("value is foobar".to_string())
    );
    assert_eq!(describe_if_let_unit_enum(FooVariant::Baz), None);
    assert_eq!(describe_if_let_unit_enum(FooVariant::Qux(1)), None);
}

#[test]
fn test_while_let() {
    assert_eq!(describe_while_let(None), Vec::<String>::new());
    assert_eq!(
        describe_while_let(Some(7)),
        vec![
            "`i` is `7`. Try again.",
            "`i` is `8`. Try again.",
            "`i` is `9`. Try again.",
            "Greater than 9, quit!"
        ]
    );
    assert_eq!(describe_while_let(Some(10)), vec!["Greater than 9, quit!"]);
}
