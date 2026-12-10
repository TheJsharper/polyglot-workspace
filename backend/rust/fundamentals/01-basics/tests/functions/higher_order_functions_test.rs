use basics::functions::higher_order_functions::*;

#[test]
fn test_is_even() {
    assert!(basics::functions::is_even(2));
    assert!(!basics::functions::is_even(3));
}

#[test]
fn test_is_odd() {
    assert!(basics::functions::is_odd(3));
    assert!(!basics::functions::is_odd(2));
}

#[test]
fn test_imperative_sum() {
    assert_eq!(imperative_sum(5), 15);
}

#[test]
fn test_functional_sum() {
    assert_eq!(functional_sum(5), 15);
}

#[test]
fn test_find_the_sum_of_odd_squares_below_upper_limit() {
    assert_eq!(find_the_sum_of_odd_squares_below_upper_limit(10), 10);
    assert_eq!(find_the_sum_of_odd_squares_below_upper_limit(0), 0);
}

#[test]
fn test_functional_sum_of_odd_squares_below_upper_limit() {
    assert_eq!(functional_sum_of_odd_squares_below_upper_limit(10), 10);
    assert_eq!(functional_sum_of_odd_squares_below_upper_limit(0), 0);
}

#[test]
fn test_double_values() {
    assert_eq!(double_values(&[1, 2, 3]), vec![2, 4, 6]);
}

#[test]
fn test_keep_positive_values() {
    assert_eq!(keep_positive_values(&[-2, -1, 0, 1, 2]), vec![1, 2]);
}

#[test]
fn test_sum_with_fold() {
    assert_eq!(sum_with_fold(&[1, 2, 3, 4]), 10);
    assert_eq!(sum_with_fold(&[]), 0);
}

#[test]
fn test_contains_negative() {
    assert!(contains_negative(&[1, -2, 3]));
    assert!(!contains_negative(&[1, 2, 3]));
}

#[test]
fn test_all_are_positive() {
    assert!(all_are_positive(&[1, 2, 3]));
    assert!(!all_are_positive(&[1, 0, 3]));
    assert!(!all_are_positive(&[]));
}

#[test]
fn test_take_until_non_positive() {
    assert_eq!(take_until_non_positive(&[1, 2, 0, 3]), vec![1, 2]);
}

#[test]
fn test_transform_values() {
    assert_eq!(transform_values(&[1, 2, 3], 4), vec![5, 6, 7]);
}
