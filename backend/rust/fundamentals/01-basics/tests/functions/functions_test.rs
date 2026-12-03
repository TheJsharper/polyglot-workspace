use basics::functions::*;

#[test]
fn test_is_divisible_by() {
    assert!(is_divisible_by(10, 2));
    assert!(!is_divisible_by(10, 3));
}

#[test]
fn test_is_even() {
    assert!(is_even(4));
    assert!(!is_even(5));
}

#[test]
fn test_is_odd() {
    assert!(is_odd(5));
    assert!(!is_odd(4));
}

#[test]
fn test_is_positive() {
    assert!(is_positive(5));
    assert!(!is_positive(-5));
}

#[test]
fn test_is_negative() {
    assert!(is_negative(-5));
    assert!(!is_negative(5));
}

#[test]
fn test_is_zero() {
    assert!(is_zero(0));
    assert!(!is_zero(5));
}
#[test]
fn test_fibonacci() {
    assert_eq!(fibonacci(0), 0);
    assert_eq!(fibonacci(1), 1);
    assert_eq!(fibonacci(5), 5);
}

#[test]
fn test_factorial() {
    assert_eq!(factorial(0), 1);
    assert_eq!(factorial(1), 1);
    assert_eq!(factorial(5), 120);
}

#[test]
fn test_square() {
    assert_eq!(square(2), 4);
    assert_eq!(square(-3), 9);
}

#[test]
fn test_fizz_buzz_to() {
    assert_eq!(fizz_buzz_to(5), vec!["1", "2", "Fizz", "4", "Buzz"]);
}

#[test]
fn test_fizz_buzz() {
    assert_eq!(fizz_buzz(3), "Fizz");
    assert_eq!(fizz_buzz(5), "Buzz");
    assert_eq!(fizz_buzz(15), "FizzBuzz");
    assert_eq!(fizz_buzz(2), "2");
}

#[test]
fn test_is_divisible_by_zero() {
    assert!(!is_divisible_by(10, 0));
}

#[test]
fn test_is_even_zero() {
    assert!(is_even(0));
}

#[test]
fn test_is_odd_zero() {
    assert!(!is_odd(0));
}

#[test]
fn test_is_positive_zero() {
    assert!(!is_positive(0));
}

#[test]
fn test_is_negative_zero() {
    assert!(!is_negative(0));
}

#[test]
fn test_is_zero_zero() {
    assert!(is_zero(0));
}
