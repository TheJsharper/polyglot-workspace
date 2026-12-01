use basics::arrays_slices::*;

#[test]
fn test_is_array_contains() {
    let array = [1, 2, 3, 4, 5];
    assert_eq!(is_array_contains(&array, 3).unwrap(), true);
    assert_eq!(is_array_contains(&array, 6).unwrap(), false);
}

#[test]
fn test_initialize_all_the_same_value() {
    let mut array = [1, 2, 3, 4, 5];
    initialize_all_the_same_value(&mut array, 10).unwrap();
    assert_eq!(array, [10, 10, 10, 10, 10]);
}

#[test]
fn test_first_element() {
    let array = [1, 2, 3, 4, 5];
    assert_eq!(first_element(&array), Some(1));
    assert_eq!(first_element(&[]), None);
}

#[test]
fn test_last_element() {
    let array = [1, 2, 3, 4, 5];
    assert_eq!(last_element(&array), Some(5));
    assert_eq!(last_element(&[]), None);
}

#[test]
fn test_array_length() {
    let array = [1, 2, 3, 4, 5];
    assert_eq!(array_length(&array), 5);
    assert_eq!(array_length(&[]), 0);
}

#[test]
fn test_array_sum() {
    let array = [1, 2, 3, 4, 5];
    assert_eq!(array_sum(&array), 15);
    assert_eq!(array_sum(&[]), 0);
}

#[test]
fn test_array_average() {
    let array = [1, 2, 3, 4, 5];
    assert_eq!(array_average(&array), Some(3.0));
    assert_eq!(array_average(&[]), None);
}

#[test]
fn test_array_max() {
    let array = [1, 2, 3, 4, 5];
    assert_eq!(array_max(&array), Some(5));
    assert_eq!(array_max(&[]), None);
}

#[test]
fn test_array_min() {
    let array = [1, 2, 3, 4, 5];
    assert_eq!(array_min(&array), Some(1));
    assert_eq!(array_min(&[]), None);
}

#[test]
fn test_get_by_index_result() {
    let array = [1, 2, 3, 4, 5];
    assert_eq!(get_by_index_result(&array, 2).unwrap(), 3);
}

#[test]
fn test_get_array_are_stack_allocated_bytes() {
    let array = [1, 2, 3, 4, 5];
    assert_eq!(get_array_are_stack_allocated_bytes(&array).unwrap(), true);
}

#[test]
fn test_get_array_are_heap_allocated_bytes() {
    let array = [1, 2, 3, 4, 5];
    assert_eq!(get_array_are_heap_allocated_bytes(&array).unwrap(), false);
}
#[test]
fn test_analyze_slice() {
    let array = [1, 2, 3, 4, 5];
    let slice = analyze_slice(&array);
    assert_eq!(slice, &array);
}

#[test]
fn test_analyze_mut_slice() {
    let mut array = [1, 2, 3, 4, 5];
    let slice = analyze_mut_slice(&mut array);
    assert_eq!(slice, &[1, 2, 3, 4, 5]);
}

#[test]
fn test_is_array_contains_false() {
    let array = [1, 2, 3, 4, 5];
    assert_eq!(is_array_contains(&array, 6).unwrap(), false);
}

#[test]
fn test_is_array_contains_true() {
    let array = [1, 2, 3, 4, 5];
    assert_eq!(is_array_contains(&array, 3).unwrap(), true);
}

#[test]
fn test_element_result() {
    let array = [1, 2, 3, 4, 5];
    assert_eq!(get_by_index_result(&array, 2).unwrap(), 3);
}

#[test]
fn test_element_result_out_of_bounds() {
    let array = [1, 2, 3, 4, 5];
    assert!(get_by_index_result(&array, 10).is_err());
}

#[test]
fn test_last_element_result() {
    let array = [1, 2, 3, 4, 5];
    assert_eq!(last_element_result(&array).unwrap(), 5);
}

#[test]
fn test_last_element_result_empty() {
    let array: [i32; 0] = [];
    assert!(last_element_result(&array).is_err());
}

#[test]
fn test_array_sum_result() {
    let array = [1, 2, 3, 4, 5];
    assert_eq!(array_sum_result(&array).unwrap(), 15);
}

#[test]
fn test_array_sum_result_empty() {
    let array: [i32; 0] = [];
    assert!(array_sum_result(&array).is_err());
}
#[test]
fn test_array_sum_result_large() {
    let array = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    assert_eq!(array_sum_result(&array).unwrap(), 55);
}

#[test]
fn test_array_sum_result_negative() {
    let array = [-1, -2, -3, -4, -5];
    assert_eq!(array_sum_result(&array).unwrap(), -15);
}

#[test]
fn test_array_average_result() {
    let array = [1, 2, 3, 4, 5];
    assert_eq!(array_average_result(&array).unwrap(), 3.0);
}

#[test]
fn test_array_average_result_empty() {
    let array: [i32; 0] = [];
    assert!(array_average_result(&array).is_err());
}
#[test]
fn test_array_average_result_negative() {
    let array = [-1, -2, -3, -4, -5];
    assert_eq!(array_average_result(&array).unwrap(), -3.0);
}

#[test]
fn test_array_max_result() {
    let array = [1, 2, 3, 4, 5];
    assert_eq!(array_max_result(&array).unwrap(), 5);
}
#[test]
fn test_array_max_result_empty() {
    let array: [i32; 0] = [];
    assert!(array_max_result(&array).is_err());
}
#[test]
fn test_array_min_result() {
    let array = [1, 2, 3, 4, 5];
    assert_eq!(array_min_result(&array).unwrap(), 1);
}
#[test]
fn test_array_min_result_empty() {
    let array: [i32; 0] = [];
    assert!(array_min_result(&array).is_err());
}
#[test]
fn test_array_min_result_negative() {
    let array = [-1, -2, -3, -4, -5];
    assert_eq!(array_min_result(&array).unwrap(), -5);
}
#[test]
fn test_array_sum_nonempty() {
    let array = [1, 2, 3];
    assert_eq!(array_sum_result(&array).unwrap(), 6);
}
#[test]
fn test_array_sum_empty() {
    let array: [i32; 0] = [];
    assert!(array_sum_result(&array).is_err());
}
#[test]
fn test_array_average_nonempty() {
    let array = [1, 2, 3];
    assert_eq!(array_average_result(&array).unwrap(), 2.0);
}
#[test]
fn test_array_average_empty() {
    let array: [i32; 0] = [];
    assert!(array_average_result(&array).is_err());
}
