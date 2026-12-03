use basics::control_flows::loops;

#[test]
fn test_example_loop_completes() {
    loops::example_loop();
}

#[test]
fn test_example_loop_returning_value() {
    assert_eq!(loops::example_loop_returning_value(), 20);
    assert_eq!(basics::control_flows::example_loop_returning_value(), 20);
}

#[test]
fn test_example_nested_labeled_loops_completes() {
    loops::example_nested_labeled_loops();
}

#[test]
fn test_get_max() {
    assert_eq!(loops::get_max(5), 5);
    assert_eq!(loops::get_max(1), 1);
    assert_eq!(loops::get_max(0), 1);
}

#[test]
fn test_get_min() {
    assert_eq!(loops::get_min(5), 1);
    assert_eq!(loops::get_min(1), 1);
    assert_eq!(loops::get_min(0), 1);
}

#[test]
fn test_get_sum() {
    assert_eq!(loops::get_sum(5), 15);
    assert_eq!(loops::get_sum(0), 0);
    assert_eq!(loops::get_sum(-3), 0);
}

#[test]
fn test_get_product() {
    assert_eq!(loops::get_product(5), 120);
    assert_eq!(loops::get_product(1), 1);
    assert_eq!(loops::get_product(0), 1);
    assert_eq!(loops::get_product(-3), 1);
}

#[test]
fn test_get_average() {
    assert_eq!(loops::get_average(5), 3.0);
    assert_eq!(loops::get_average(2), 1.5);
    assert!(loops::get_average(0).is_nan());
}

#[test]
fn test_get_count() {
    assert_eq!(loops::get_count(5), 5);
    assert_eq!(loops::get_count(0), 0);
    assert_eq!(loops::get_count(-3), 0);
}

#[test]
fn test_get_even_count() {
    assert_eq!(loops::get_even_count(5), 2);
    assert_eq!(loops::get_even_count(6), 3);
    assert_eq!(loops::get_even_count(0), 0);
    assert_eq!(loops::get_even_count(-3), 0);
}

#[test]
fn test_get_odd_count() {
    assert_eq!(loops::get_odd_count(5), 3);
    assert_eq!(loops::get_odd_count(6), 3);
    assert_eq!(loops::get_odd_count(0), 0);
    assert_eq!(loops::get_odd_count(-3), 0);
}

#[test]
fn test_get_max_from_array() {
    assert_eq!(loops::get_max_from_array(&[-4, 8, 3, 8]), 8);
    assert_eq!(loops::get_max_from_array(&[-4, -2, -8]), -2);
    assert_eq!(loops::get_max_from_array(&[7]), 7);
}

#[test]
#[should_panic(expected = "index out of bounds")]
fn test_get_max_from_empty_array_panics() {
    loops::get_max_from_array(&[]);
}

#[test]
fn test_get_min_from_array() {
    assert_eq!(loops::get_min_from_array(&[4, -8, 3, -8]), -8);
    assert_eq!(loops::get_min_from_array(&[4, 2, 8]), 2);
    assert_eq!(loops::get_min_from_array(&[7]), 7);
}

#[test]
#[should_panic(expected = "index out of bounds")]
fn test_get_min_from_empty_array_panics() {
    loops::get_min_from_array(&[]);
}

#[test]
fn test_get_sum_from_array() {
    assert_eq!(loops::get_sum_from_array(&[-4, 8, 3]), 7);
    assert_eq!(loops::get_sum_from_array(&[7]), 7);
    assert_eq!(loops::get_sum_from_array(&[]), 0);
}

#[test]
fn test_get_product_from_array() {
    assert_eq!(loops::get_product_from_array(&[-2, 3, 4]), -24);
    assert_eq!(loops::get_product_from_array(&[2, 0, 4]), 0);
    assert_eq!(loops::get_product_from_array(&[7]), 7);
    assert_eq!(loops::get_product_from_array(&[]), 1);
}

#[test]
fn test_get_average_from_array() {
    assert_eq!(loops::get_average_from_array(&[-4, 8, 2]), 2.0);
    assert_eq!(loops::get_average_from_array(&[1, 2]), 1.5);
    assert_eq!(loops::get_average_from_array(&[7]), 7.0);
    assert!(loops::get_average_from_array(&[]).is_nan());
}

#[test]
fn test_get_even_count_from_array() {
    assert_eq!(loops::get_even_count_from_array(&[-3, -2, 0, 1, 4]), 3);
    assert_eq!(loops::get_even_count_from_array(&[1, 3]), 0);
    assert_eq!(loops::get_even_count_from_array(&[]), 0);
}

#[test]
fn test_get_odd_count_from_array() {
    assert_eq!(loops::get_odd_count_from_array(&[-3, -2, 0, 1, 4]), 2);
    assert_eq!(loops::get_odd_count_from_array(&[0, 2]), 0);
    assert_eq!(loops::get_odd_count_from_array(&[]), 0);
}

#[test]
fn test_get_max_from_array_loop() {
    assert_eq!(loops::get_max_from_array_loop(&[-4, 8, 3, 8]), 8);
    assert_eq!(loops::get_max_from_array_loop(&[-4, -2, -8]), -2);
    assert_eq!(loops::get_max_from_array_loop(&[7]), 7);
}

#[test]
#[should_panic(expected = "index out of bounds")]
fn test_get_max_from_empty_array_loop_panics() {
    loops::get_max_from_array_loop(&[]);
}

#[test]
fn test_get_min_from_array_loop() {
    assert_eq!(loops::get_min_from_array_loop(&[4, -8, 3, -8]), -8);
    assert_eq!(loops::get_min_from_array_loop(&[4, 2, 8]), 2);
    assert_eq!(loops::get_min_from_array_loop(&[7]), 7);
}

#[test]
#[should_panic(expected = "index out of bounds")]
fn test_get_min_from_empty_array_loop_panics() {
    loops::get_min_from_array_loop(&[]);
}

#[test]
fn test_get_sum_from_array_loop() {
    assert_eq!(loops::get_sum_from_array_loop(&[-4, 8, 3]), 7);
    assert_eq!(loops::get_sum_from_array_loop(&[7]), 7);
    assert_eq!(loops::get_sum_from_array_loop(&[]), 0);
}

#[test]
fn test_get_product_from_array_loop() {
    assert_eq!(loops::get_product_from_array_loop(&[-2, 3, 4]), -24);
    assert_eq!(loops::get_product_from_array_loop(&[2, 0, 4]), 0);
    assert_eq!(loops::get_product_from_array_loop(&[7]), 7);
    assert_eq!(loops::get_product_from_array_loop(&[]), 1);
}
