pub fn is_divisible_by(number: i32, divisor: i32) -> bool {
    if divisor == 0 {
        return false;
    }
    number % divisor == 0
}
pub fn is_even(number: i32) -> bool {
    number % 2 == 0
}
pub fn is_odd(number: i32) -> bool {
    number % 2 != 0
}
pub fn is_positive(number: i32) -> bool {
    number > 0
}

pub fn is_negative(number: i32) -> bool {
    number < 0
}
pub fn is_zero(number: i32) -> bool {
    number == 0
}

pub fn fibonacci(n: u32) -> u32 {
    if n == 0 {
        return 0;
    } else if n == 1 {
        return 1;
    }
    fibonacci(n - 1) + fibonacci(n - 2)
}

pub fn factorial(n: u32) -> u32 {
    if n == 0 {
        return 1;
    }
    n * factorial(n - 1)
}

pub fn fizz_buzz(number: i32) -> String {
    if number % 3 == 0 && number % 5 == 0 {
        return String::from("FizzBuzz");
    } else if number % 3 == 0 {
        return String::from("Fizz");
    } else if number % 5 == 0 {
        return String::from("Buzz");
    }
    number.to_string()
}

pub fn square(number: i32) -> i32 {
    number * number
}

pub fn fizz_buzz_to(n: i32) -> Vec<String> {
    let mut result = Vec::new();
    for i in 1..=n {
        result.push(fizz_buzz(i));
    }
    result
}
