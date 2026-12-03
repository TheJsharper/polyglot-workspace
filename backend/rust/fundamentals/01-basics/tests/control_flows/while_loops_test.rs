use basics::control_flows::while_loops::*;

#[test]
fn test_example_while_loop() {
    assert_eq!(example_while_loop(), 5);
}

#[test]
fn test_example_while_loop_returning_value() {
    assert_eq!(example_while_loop_returning_value(), 20);
}

#[test]
fn test_example_nested_while_loops() {
    assert_eq!(example_nested_while_loops(), 3);
}

#[test]
fn test_get_sum_while_loop() {
    assert_eq!(get_sum_while_loop(5), 15);
    assert_eq!(get_sum_while_loop(1), 1);
    assert_eq!(get_sum_while_loop(0), 0);
    assert_eq!(get_sum_while_loop(-3), 0);
}

#[test]
fn test_get_product_while_loop() {
    assert_eq!(get_product_while_loop(5), 120);
    assert_eq!(get_product_while_loop(1), 1);
    assert_eq!(get_product_while_loop(0), 1);
    assert_eq!(get_product_while_loop(-3), 1);
}

#[test]
fn test_get_average_while_loop() {
    assert_eq!(get_average_while_loop(5), 3.0);
    assert_eq!(get_average_while_loop(2), 1.5);
    assert_eq!(get_average_while_loop(1), 1.0);
    assert!(get_average_while_loop(0).is_nan());
    assert!(get_average_while_loop(-3).is_nan());
}

#[test]
fn test_get_count_while_loop() {
    assert_eq!(get_count_while_loop(5), 5);
    assert_eq!(get_count_while_loop(1), 1);
    assert_eq!(get_count_while_loop(0), 0);
    assert_eq!(get_count_while_loop(-3), 0);
}
#[test]
fn test_get_even_count_while_loop() {
    assert_eq!(get_even_count_while_loop(5), 2);
    assert_eq!(get_even_count_while_loop(6), 3);
    assert_eq!(get_even_count_while_loop(1), 0);
    assert_eq!(get_even_count_while_loop(0), 0);
    assert_eq!(get_even_count_while_loop(-3), 0);
}
#[test]
fn test_get_odd_count_while_loop() {
    assert_eq!(get_odd_count_while_loop(5), 3);
    assert_eq!(get_odd_count_while_loop(6), 3);
    assert_eq!(get_odd_count_while_loop(1), 1);
    assert_eq!(get_odd_count_while_loop(0), 0);
    assert_eq!(get_odd_count_while_loop(-3), 0);
}
#[test]
fn test_get_max_while_loop() {
    assert_eq!(get_max_while_loop(5), 5);
    assert_eq!(get_max_while_loop(1), 1);
    assert_eq!(get_max_while_loop(0), 1);
    assert_eq!(get_max_while_loop(-3), 1);
}
#[test]
fn test_get_min_while_loop() {
    assert_eq!(get_min_while_loop(5), 1);
    assert_eq!(get_min_while_loop(1), 1);
    assert_eq!(get_min_while_loop(0), 1);
    assert_eq!(get_min_while_loop(-3), 1);
}
#[test]
fn test_get_max_from_array_while_loop() {
    let arr = [1, 2, 3, 4, 5];
    assert_eq!(get_max_from_array_while_loop(&arr), 5);
    assert_eq!(get_max_from_array_while_loop(&[-4, -2, -8, -2]), -2);
    assert_eq!(get_max_from_array_while_loop(&[7]), 7);
    assert_eq!(get_max_from_array_while_loop(&[]), 1);
}
#[test]
fn test_get_min_from_array_while_loop() {
    let arr = [1, 2, 3, 4, 5];
    assert_eq!(get_min_from_array_while_loop(&arr), 1);
    assert_eq!(get_min_from_array_while_loop(&[4, -8, 3, -8]), -8);
    assert_eq!(get_min_from_array_while_loop(&[7]), 7);
    assert_eq!(get_min_from_array_while_loop(&[]), 1);
}
#[test]
fn test_get_sum_from_array_while_loop() {
    let arr = [1, 2, 3, 4, 5];
    assert_eq!(get_sum_from_array_while_loop(&arr), 15);
    assert_eq!(get_sum_from_array_while_loop(&[-4, 8, 3]), 7);
    assert_eq!(get_sum_from_array_while_loop(&[7]), 7);
    assert_eq!(get_sum_from_array_while_loop(&[]), 0);
}
#[test]
fn test_get_average_from_array_while_loop() {
    let arr = [1, 2, 3, 4, 5];
    assert_eq!(get_average_from_array_while_loop(&arr), 3.0);
    assert_eq!(get_average_from_array_while_loop(&[-4, 8, 2]), 2.0);
    assert_eq!(get_average_from_array_while_loop(&[1, 2]), 1.5);
    assert_eq!(get_average_from_array_while_loop(&[7]), 7.0);
    assert!(get_average_from_array_while_loop(&[]).is_nan());
}

#[test]
fn test_get_even_count_from_array_while_loop() {
    assert_eq!(get_even_count_from_array_while_loop(&[-3, -2, 0, 1, 4]), 3);
    assert_eq!(get_even_count_from_array_while_loop(&[1, 3]), 0);
    assert_eq!(get_even_count_from_array_while_loop(&[]), 0);
}

#[test]
fn test_get_odd_count_from_array_while_loop() {
    assert_eq!(get_odd_count_from_array_while_loop(&[-3, -2, 0, 1, 4]), 2);
    assert_eq!(get_odd_count_from_array_while_loop(&[0, 2]), 0);
    assert_eq!(get_odd_count_from_array_while_loop(&[]), 0);
}

#[test]
fn test_find_in_array_while_loop() {
    let arr = [4, -2, 7, -2];
    assert!(find_in_array_while_loop(&arr, 4));
    assert!(find_in_array_while_loop(&arr, -2));
    assert!(find_in_array_while_loop(&arr, 7));
    assert!(!find_in_array_while_loop(&arr, 3));
    assert!(!find_in_array_while_loop(&[], 3));
}

#[test]
fn test_find_index_in_array_while_loop() {
    let arr = [4, -2, 7, -2];
    assert_eq!(find_index_in_array_while_loop(&arr, 4), Some(0));
    assert_eq!(find_index_in_array_while_loop(&arr, -2), Some(1));
    assert_eq!(find_index_in_array_while_loop(&arr, 7), Some(2));
    assert_eq!(find_index_in_array_while_loop(&arr, 3), None);
    assert_eq!(find_index_in_array_while_loop(&[], 3), None);
}

#[test]
fn test_find_last_index_in_array_while_loop() {
    let arr = [4, -2, 7, -2];
    assert_eq!(find_last_index_in_array_while_loop(&arr, 4), Some(0));
    assert_eq!(find_last_index_in_array_while_loop(&arr, -2), Some(3));
    assert_eq!(find_last_index_in_array_while_loop(&arr, 7), Some(2));
    assert_eq!(find_last_index_in_array_while_loop(&arr, 3), None);
    assert_eq!(find_last_index_in_array_while_loop(&[], 3), None);
}
