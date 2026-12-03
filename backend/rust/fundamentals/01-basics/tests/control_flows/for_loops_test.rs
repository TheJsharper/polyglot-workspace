use basics::control_flows::for_loops::*;

#[test]
fn test_example_for_loop() {
    assert_eq!(example_for_loop(1, 4), 4);
    assert_eq!(example_for_loop(-2, 1), 1);
    assert_eq!(example_for_loop(3, 3), 3);
    assert_eq!(example_for_loop(5, 2), 5);
    assert_eq!(example_for_loop(i32::MAX - 1, i32::MAX), i32::MAX);
}

#[test]
fn test_get_sum_from_array_for_loop() {
    assert_eq!(get_sum_from_array_for_loop(&[1, 2, 3]), 6);
    assert_eq!(get_sum_from_array_for_loop(&[-4, 8, 3]), 7);
    assert_eq!(get_sum_from_array_for_loop(&[7]), 7);
    assert_eq!(get_sum_from_array_for_loop(&[]), 0);
}

#[test]
fn test_get_product_from_array_for_loop() {
    assert_eq!(get_product_from_array_for_loop(&[-2, 3, 4]), -24);
    assert_eq!(get_product_from_array_for_loop(&[2, 0, 4]), 0);
    assert_eq!(get_product_from_array_for_loop(&[7]), 7);
    assert_eq!(get_product_from_array_for_loop(&[]), 1);
}

#[test]
fn test_get_average_from_array_for_loop() {
    assert_eq!(get_average_from_array_for_loop(&[-4, 8, 2]), 2.0);
    assert_eq!(get_average_from_array_for_loop(&[1, 2]), 1.5);
    assert_eq!(get_average_from_array_for_loop(&[7]), 7.0);
    assert!(get_average_from_array_for_loop(&[]).is_nan());
}

#[test]
fn test_find_in_array_for_loop() {
    let arr = [1, 2, 3, 4, 5];
    assert!(find_in_array_for_loop(&arr, 3));
    assert!(!find_in_array_for_loop(&arr, 6));
    assert!(find_in_array_for_loop(&arr, 1));
    assert!(find_in_array_for_loop(&arr, 5));
    assert!(!find_in_array_for_loop(&[], 3));
}

#[test]
fn test_find_index_in_array_for_loop() {
    let arr = [1, 2, 3, 4, 5];
    assert_eq!(find_index_in_array_for_loop(&arr, 3), Some(2));
    assert_eq!(find_index_in_array_for_loop(&arr, 6), None);
    assert_eq!(find_index_in_array_for_loop(&[3, 2, 3], 3), Some(0));
    assert_eq!(find_index_in_array_for_loop(&[1, 2, 3], 3), Some(2));
    assert_eq!(find_index_in_array_for_loop(&[], 3), None);
}

#[test]
fn test_find_last_index_in_array_for_loop() {
    let arr = [1, 2, 3, 4, 5, 3];
    assert_eq!(find_last_index_in_array_for_loop(&arr, 3), Some(5));
    assert_eq!(find_last_index_in_array_for_loop(&arr, 6), None);
    assert_eq!(find_last_index_in_array_for_loop(&arr, 1), Some(0));
    assert_eq!(find_last_index_in_array_for_loop(&[], 3), None);
}

#[test]
fn test_get_min_from_array_for_loop() {
    let arr = [3, 1, 4, 1, 5, 9];
    assert_eq!(get_min_from_array_for_loop(&arr), Some(1));
    let empty: [i32; 0] = [];
    assert_eq!(get_min_from_array_for_loop(&empty), None);
    assert_eq!(get_min_from_array_for_loop(&[-2, -8, -8]), Some(-8));
    assert_eq!(get_min_from_array_for_loop(&[7]), Some(7));
}

#[test]
fn test_get_max_from_array_for_loop() {
    let arr = [3, 1, 4, 1, 5, 9];
    assert_eq!(get_max_from_array_for_loop(&arr), Some(9));
    let empty: [i32; 0] = [];
    assert_eq!(get_max_from_array_for_loop(&empty), None);
    assert_eq!(get_max_from_array_for_loop(&[-4, -2, -2]), Some(-2));
    assert_eq!(get_max_from_array_for_loop(&[7]), Some(7));
}

#[test]
fn test_get_count_from_array_for_loop() {
    let arr = [1, 2, 3, 4, 5];
    assert_eq!(get_count_from_array_for_loop(&arr), 5);
    let empty: [i32; 0] = [];
    assert_eq!(get_count_from_array_for_loop(&empty), 0);
}

#[test]
fn test_get_even_count_from_array_for_loop() {
    let arr = [1, 2, 3, 4, 5];
    assert_eq!(get_even_count_from_array_for_loop(&arr), 2);
    assert_eq!(get_even_count_from_array_for_loop(&[-3, -2, 0, 1, 4]), 3);
    assert_eq!(get_even_count_from_array_for_loop(&[1, 3]), 0);
    assert_eq!(get_even_count_from_array_for_loop(&[]), 0);
}

#[test]
fn test_get_odd_count_from_array_for_loop() {
    let arr = [1, 2, 3, 4, 5];
    assert_eq!(get_odd_count_from_array_for_loop(&arr), 3);
    assert_eq!(get_odd_count_from_array_for_loop(&[-3, -2, 0, 1, 4]), 2);
    assert_eq!(get_odd_count_from_array_for_loop(&[0, 2]), 0);
    assert_eq!(get_odd_count_from_array_for_loop(&[]), 0);
}

#[test]
fn test_get_sum_from_to() {
    assert_eq!(get_sum_from_to(1, 5), 15);
    assert_eq!(get_sum_from_to(3, 3), 3);
    assert_eq!(get_sum_from_to(-2, 2), 0);
    assert_eq!(get_sum_from_to(3, 1), 0);
}

#[test]
fn test_get_product_from_to() {
    assert_eq!(get_product_from_to(1, 5), 120);
    assert_eq!(get_product_from_to(3, 3), 3);
    assert_eq!(get_product_from_to(-2, 1), 0);
    assert_eq!(get_product_from_to(-3, -2), 6);
    assert_eq!(get_product_from_to(3, 1), 1);
}

#[test]
fn test_get_reverse_from_to() {
    assert_eq!(get_reverse_from_to(1, 5), vec![5, 4, 3, 2, 1]);
    assert_eq!(get_reverse_from_to(3, 3), vec![3]);
    assert_eq!(get_reverse_from_to(-2, 1), vec![1, 0, -1, -2]);
    assert!(get_reverse_from_to(3, 1).is_empty());
}

#[test]
fn test_iterate_array_for_loop() {
    let arr = [1, 2, 3, 4, 5];
    assert_eq!(iterate_array_for_loop(&arr), vec![1, 2, 3, 4, 5]);
    assert_eq!(iterate_array_for_loop(&[-1, 0, -1]), vec![-1, 0, -1]);
    assert!(iterate_array_for_loop(&[]).is_empty());
}

#[test]
fn test_iterate_vec_for_loop() {
    let vec = vec![1, 2, 3, 4, 5];
    assert_eq!(iterate_vec_for_loop(&vec), vec![1, 2, 3, 4, 5]);
    assert_eq!(iterate_vec_for_loop(&vec![-1, 0, -1]), vec![-1, 0, -1]);
    assert!(iterate_vec_for_loop(&vec![]).is_empty());
    assert_eq!(vec, vec![1, 2, 3, 4, 5]);
}

#[test]
fn test_find_in_vec_for_loop() {
    let vec = vec![1, 2, 3, 4, 5];
    assert!(find_in_vec_for_loop(&vec, 3));
    assert!(!find_in_vec_for_loop(&vec, 6));
    assert!(find_in_vec_for_loop(&vec, 1));
    assert!(find_in_vec_for_loop(&vec, 5));
    assert!(!find_in_vec_for_loop(&vec![], 3));
}

#[test]
fn test_find_index_in_vec_for_loop() {
    let vec = vec![1, 2, 3, 4, 5];
    assert_eq!(find_index_in_vec_for_loop(&vec, 3), Some(2));
    assert_eq!(find_index_in_vec_for_loop(&vec, 6), None);
    assert_eq!(find_index_in_vec_for_loop(&vec![3, 2, 3], 3), Some(0));
    assert_eq!(find_index_in_vec_for_loop(&vec![1, 2, 3], 3), Some(2));
    assert_eq!(find_index_in_vec_for_loop(&vec![], 3), None);
}

#[test]
fn test_find_name_in_vec_for_loop_return_str() {
    let vec = vec![String::from("Alice"), String::from("Bob")];
    assert_eq!(
        find_name_in_vec_for_loop_return_str(&vec, "Alice"),
        Some(&String::from("Alice"))
    );
    assert_eq!(find_name_in_vec_for_loop_return_str(&vec, "Charlie"), None);
    assert!(std::ptr::eq(
        find_name_in_vec_for_loop_return_str(&vec, "Bob").unwrap(),
        &vec[1]
    ));
    assert_eq!(find_name_in_vec_for_loop_return_str(&vec![], "Alice"), None);
    let duplicates = vec![String::from("Bob"), String::from("Bob")];
    assert!(std::ptr::eq(
        find_name_in_vec_for_loop_return_str(&duplicates, "Bob").unwrap(),
        &duplicates[0]
    ));
}

#[test]
fn test_name_examples_output() {
    const CHILD: &str = "FOR_LOOPS_TEST_OUTPUT_CHILD";
    if std::env::var_os(CHILD).is_some() {
        println!("--- names start ---");
        example_iterating_names();
        example_consuming_names();
        example_mutating_names();
        println!("--- names end ---");
        return;
    }

    let test_thread = std::thread::current();
    let test_name = test_thread.name().expect("test thread has no name");
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test_name, "--nocapture"])
        .env(CHILD, "1")
        .output()
        .expect("failed to run name examples");
    assert!(output.status.success(), "child test failed: {output:?}");
    let stdout = String::from_utf8(output.stdout).expect("output is not UTF-8");
    let actual = stdout
        .split_once("--- names start ---")
        .expect("missing start marker")
        .1
        .split_once("--- names end ---")
        .expect("missing end marker")
        .0;
    let lines: Vec<_> = actual.lines().filter(|line| !line.is_empty()).collect();
    assert_eq!(
        lines,
        [
            "Hello Bob",
            "Hello Frank",
            "There is a rustacean among us!",
            "Hello Bob",
            "Hello Frank",
            "There is a rustacean among us!",
            "[\"Hello\", \"Hello\", \"There is a rustacean among us!\"]",
        ]
    );
}
