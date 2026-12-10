use basics::functions::standard_iterator_methods::*;

#[test]
fn test_find_first_even() {
    assert_eq!(find_first_even(&[1, 2, 4, 6]), Some(&2));
    assert_eq!(find_first_even(&[1, 3, 5]), None);
}

#[test]
fn test_find_last_even() {
    assert_eq!(find_last_even(&[1, 2, 4, 6]), Some(&6));
    assert_eq!(find_last_even(&[1, 3, 5]), None);
}

#[test]
fn test_find_first_even_position() {
    assert_eq!(find_first_even_position(&[1, 3, 4, 6]), Some(2));
    assert_eq!(find_first_even_position(&[1, 3, 5]), None);
}

#[test]
fn test_parse_first_positive() {
    assert_eq!(parse_first_positive(&["bad", "-2", "7", "9"]), Some(7));
    assert_eq!(parse_first_positive(&["bad", "-2", "0"]), None);
}

#[test]
fn test_find_stops_after_first_match() {
    let values = [1, 2, 3, 4, 5];

    let (found, visited) = find_first_match_with_visits(&values, 2);

    assert_eq!(found, Some(&2));
    assert_eq!(visited, 2);
}

#[test]
fn test_positioning_methods() {
    assert_eq!(next_example(&[1, 2, 3]), (Some(1), 2));
    assert_eq!(size_hint_example(&[1, 2, 3]), (3, Some(3)));
    assert_eq!(count_example(&[1, 2, 3]), 3);
    assert_eq!(last_example(&[1, 2, 3]), Some(3));
    assert_eq!(nth_example(&[1, 2, 3], 1), Some(2));
    assert_eq!(step_by_example(&[1, 2, 3, 4], 2), vec![1, 3]);
}

#[test]
fn test_combining_methods() {
    assert_eq!(chain_example(&[1, 2], &[3, 4]), vec![1, 2, 3, 4]);
    assert_eq!(zip_example(&[1, 2], &[10, 20, 30]), vec![(1, 10), (2, 20)]);
    assert_eq!(
        enumerate_example(&["a", "b"]),
        vec![(0, "a".into()), (1, "b".into())]
    );
    assert_eq!(
        unzip_example(&[(1, "a".into()), (2, "b".into())]),
        (vec![1, 2], vec!["a".to_string(), "b".to_string()])
    );
}

#[test]
fn test_mapping_filtering_and_side_effect_methods() {
    assert_eq!(map_example(&[1, 2, 3]), vec![2, 4, 6]);
    assert_eq!(for_each_example(&[1, 2, 3]), 6);
    assert_eq!(filter_example(&[1, 2, 3, 4]), vec![2, 4]);
    assert_eq!(filter_map_example(&["1", "x", "2"]), vec![1, 2]);
    assert_eq!(inspect_example(&[1, 2]), (vec![1, 2], vec![1, 2]));
}

#[test]
fn test_bounded_iteration_methods() {
    assert_eq!(peekable_example(&[1, 2, 3]), (Some(1), Some(1), Some(2)));
    assert_eq!(skip_while_example(&[-2, -1, 0, 1]), vec![0, 1]);
    assert_eq!(take_while_example(&[1, 4, 5, 6]), vec![1, 4]);
    assert_eq!(map_while_example(&[1, 2, -1, 3]), vec![10, 20]);
    assert_eq!(skip_example(&[1, 2, 3, 4], 2), vec![3, 4]);
    assert_eq!(take_example(&[1, 2, 3, 4], 2), vec![1, 2]);
}

#[test]
fn test_stateful_adapter_methods() {
    assert_eq!(scan_example(&[1, 2, 3]), vec![1, 3, 6]);
    assert_eq!(flat_map_example(&[1, 2]), vec![1, 10, 2, 20]);
    assert_eq!(
        flatten_example(&[vec![1, 2], vec![], vec![3]]),
        vec![1, 2, 3]
    );
    assert_eq!(fuse_example(&[1, 2, 3]), vec![1, 2, 3]);
    assert_eq!(by_ref_example(&[1, 2, 3, 4]), (vec![1, 2], Some(3)));
}

#[test]
fn test_collect_and_partition_methods() {
    assert_eq!(collect_example(&[1, 2]), vec!["1", "2"]);
    assert_eq!(partition_example(&[1, 2, 3, 4]), (vec![2, 4], vec![1, 3]));
}

#[test]
fn test_fold_reduce_and_predicate_methods() {
    assert_eq!(try_fold_example(&[1, 2, 3]), Ok(6));
    assert_eq!(try_fold_example(&[1, -2, 3]), Err("negative value"));
    assert_eq!(try_for_each_example(&[1, 2, 3]), Ok(6));
    assert_eq!(try_for_each_example(&[1, -2, 3]), Err("negative value"));
    assert_eq!(fold_example(&[1, 2, 3]), 6);
    assert_eq!(reduce_example(&[1, 2, 3]), Some(6));
    assert!(all_example(&[1, 2, 3]));
    assert!(!all_example(&[1, 0, 3]));
    assert!(any_example(&[1, 0, 3]));
    assert!(!any_example(&[1, 2, 3]));
}

#[test]
fn test_search_and_extrema_methods() {
    assert_eq!(rposition_example(&[1, 2, 1], 1), Some(2));
    assert_eq!(max_example(&[1, 5, 3]), Some(5));
    assert_eq!(min_example(&[1, 5, 3]), Some(1));
    assert_eq!(
        max_by_key_example(&["a", "long", "mid"]),
        Some("long".into())
    );
    assert_eq!(max_by_example(&[-5, 2, 4]), Some(-5));
    assert_eq!(min_by_key_example(&["long", "a", "mid"]), Some("a".into()));
    assert_eq!(min_by_example(&[-5, 2, 4]), Some(2));
}

#[test]
fn test_copy_repeat_and_numeric_consumers() {
    assert_eq!(rev_example(&[1, 2, 3]), vec![3, 2, 1]);
    assert_eq!(copied_example(&[1, 2]), vec![1, 2]);
    assert_eq!(cloned_example(&["a".into(), "b".into()]), vec!["a", "b"]);
    assert_eq!(cycle_example(&[1, 2]), vec![1, 2, 1, 2]);
    assert_eq!(sum_example(&[1, 2, 3]), 6);
    assert_eq!(product_example(&[1, 2, 3]), 6);
}

#[test]
fn test_comparison_methods() {
    use std::cmp::Ordering;

    assert_eq!(cmp_example(&[1, 2], &[1, 3]), Ordering::Less);
    assert_eq!(
        partial_cmp_example(&[1.0, 2.0], &[1.0, 3.0]),
        Some(Ordering::Less)
    );
    assert!(eq_example(&[1, 2], &[1, 2]));
    assert!(ne_example(&[1, 2], &[1, 3]));
    assert!(lt_example(&[1], &[2]));
    assert!(le_example(&[1], &[1, 2]));
    assert!(gt_example(&[2], &[1]));
    assert!(ge_example(&[2], &[2]));
}

#[test]
fn test_sorted_methods() {
    assert!(is_sorted_example(&[1, 2, 3]));
    assert!(!is_sorted_example(&[2, 1, 3]));
    assert!(is_sorted_by_example(&[-1, 2, -3]));
    assert!(is_sorted_by_key_example(&["a", "bb", "ccc"]));
}

#[cfg(feature = "nightly-iterator-methods")]
#[test]
fn test_nightly_only_iterator_methods() {
    use std::cmp::Ordering;

    assert_eq!(next_chunk_example(&[1, 2, 3]), Ok([1, 2]));
    assert_eq!(advance_by_example(&[1, 2, 3], 2), (true, Some(3)));
    assert_eq!(intersperse_example(&[1, 2], 0), vec![1, 0, 2]);
    assert_eq!(intersperse_with_example(&[1, 2]), vec![1, -1, 2]);
    assert_eq!(map_windows_example(&[1, 2, 3]), vec![3, 5]);
    assert_eq!(try_collect_example(&["1", "2"]), Ok(vec![1, 2]));
    assert_eq!(collect_into_example(&[1, 2], &mut vec![0]), vec![0, 2, 4]);
    let mut partitioned = [1, 2, 3, 4];
    assert_eq!(partition_in_place_example(&mut partitioned), 2);
    assert!(partitioned[..2].iter().all(|value| value % 2 == 0));
    assert!(partitioned[2..].iter().all(|value| value % 2 != 0));
    assert_eq!(is_partitioned_example(&[2, 4, 1, 3]), true);
    assert_eq!(try_reduce_example(&[1, 2, 3]), Ok(Some(6)));
    assert_eq!(try_find_example(&[1, 2, 3], 2), Ok(Some(&2)));
    assert_eq!(array_chunks_example(&[1, 2, 3]), vec![[1, 2]]);
    assert_eq!(cmp_by_example(&[-1, 2], &[1, 3]), Ordering::Less);
    assert_eq!(
        partial_cmp_by_example(&[-1.0, 2.0], &[1.0, 3.0]),
        Some(Ordering::Less)
    );
    assert!(eq_by_example(&[-1, 2], &[1, -2]));
}
