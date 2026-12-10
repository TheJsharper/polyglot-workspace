pub fn diverging_function() -> ! {
    panic!("This function never returns!");
}
pub fn another_diverging_function() -> ! {
    panic!("This function also never returns!");
}

pub fn foo() -> ! {
    panic!("This function never returns either!");
}

pub fn some_fn() {
    ()
}

pub fn using_diverging_function() -> ! {
    diverging_function()
}
pub fn using_another_diverging_function() -> ! {
    another_diverging_function()
}
pub fn using_foo() -> ! {
    foo()
}

pub fn fail_with_message(message: &str) -> ! {
    panic!("{message}");
}

pub fn require_positive(value: i32) -> i32 {
    if value <= 0 {
        fail_with_message("value must be positive");
    }

    value
}

pub fn unwrap_required<T>(value: Option<T>) -> T {
    match value {
        Some(value) => value,
        None => fail_with_message("required value is missing"),
    }
}
