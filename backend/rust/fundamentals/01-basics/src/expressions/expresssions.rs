pub fn evaluate_expression() {
    let result = 2 + 2;
    println!("The result of the expression is: {}", result);
}

/// Returns the value of a variable binding after discarding three expressions.
#[allow(path_statements, unused_must_use)]
pub fn discarded_expressions() -> i32 {
    let x = 5;

    x;
    x + 1;
    15;

    x
}

/// Returns the value of a block's final expression.
pub fn block_expression() -> u32 {
    let x = 5u32;

    let y = {
        let x_squared = x * x;
        let x_cubed = x_squared * x;
        x_cubed + x_squared + x
    };

    y
}

/// Returns a closure that captures the value of a block expression.
pub fn semicolon_block_expression() -> impl Fn() -> i32 {
    let x: u32 = 5u32;

    let z = {
        2 * x
    };

    move || z as i32
}

fn double(x: u32) -> u32 {
    x * 2
}

/// Returns a function pointer that doubles its argument.
pub fn get_operation() -> fn(u32) -> u32 {
    double
}

/// Returns a closure that captures the supplied multiplier.
pub fn make_multiplier(factor: u32) -> impl Fn(u32) -> u32 {
    move |x| x * factor
}

/// Returns a non-capturing closure stored in a variable as a function pointer.
pub fn get_closure_operation() -> fn(u32) -> u32 {
    let double = |x: u32| x * 2;
    double
}

/// Returns a capturing closure stored in a variable.
pub fn make_stored_multiplier(factor: u32) -> impl Fn(u32) -> u32 {
    let multiply = move |x: u32| x * factor;
    multiply
}
