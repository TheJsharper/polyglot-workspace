use basics::functions::examples_in_std::*;

#[test]
fn test_get_vec_iter() {
    let vec = vec![1, 2, 3];
    let mut iter = get_vec_iter(vec);

    assert_eq!(iter.next(), Some(1));
    assert_eq!(iter.next(), Some(2));
    assert_eq!(iter.next(), Some(3));
    assert_eq!(iter.next(), None);
}

#[test]
fn test_get_vec_iter_ref() {
    let vec = vec![1, 2, 3];
    let mut iter = get_vec_iter_ref(&vec);

    assert_eq!(iter.next(), Some(&1));
    assert_eq!(iter.next(), Some(&2));
    assert_eq!(iter.next(), Some(&3));
    assert_eq!(iter.next(), None);
}

#[test]
fn test_get_vec_iter_mut() {
    let mut vec = vec![1, 2, 3];
    for value in get_vec_iter_mut(&mut vec) {
        *value *= 2;
    }

    assert_eq!(vec, vec![2, 4, 6]);
}

#[test]
fn test_get_any_iter() {
    let vec = vec![1, 2, 3];
    let mut iter = get_any_iter(vec);

    assert_eq!(iter.next(), Some(1));
    assert_eq!(iter.next(), Some(2));
    assert_eq!(iter.next(), Some(3));
    assert_eq!(iter.next(), None);
}

#[test]
fn test_any_owned() {
    let values = vec![4, 5, 6];

    assert!(!any_owned(values, 2));
}

#[test]
fn test_any_borrowed() {
    let values = vec![1, 2, 3];

    assert!(any_borrowed(&values, 2));
    assert!(!any_borrowed(&values, 4));
    assert_eq!(values, vec![1, 2, 3]);
}

#[test]
fn test_length_and_first() {
    assert_eq!(length_and_first(&[1, 2, 3]), (3, Some(1)));
    assert_eq!(length_and_first(&[]), (0, None));
}

#[test]
fn test_first_with_indexing() {
    assert_eq!(first_with_indexing(&[1, 2, 3]), 1);
}

#[test]
#[should_panic(expected = "index out of bounds")]
fn test_first_with_indexing_panics_for_empty_slice() {
    first_with_indexing(&[]);
}

#[test]
fn test_get_odd_values_from_array() {
    let arr = [1, 2, 3];
    assert!(get_odd_values_from_array(&arr));
    assert!(!get_odd_values_from_array(&[2, 2, 2]));
}

#[test]
fn test_get_even_values_from_array() {
    let arr = [1, 2, 3];
    assert!(get_even_values_from_array(&arr));
    assert!(!get_even_values_from_array(&[1, 3, 5]));
}

#[test]
fn test_get_odd_values_from_vec() {
    let vec = vec![1, 2, 3];
    assert!(get_odd_values_from_vec(&vec));
    assert!(!get_odd_values_from_vec(&vec![2, 2, 2]));
}

#[test]
fn test_get_even_values_from_vec() {
    let vec = vec![1, 2, 3];
    assert!(get_even_values_from_vec(&vec));
    assert!(!get_even_values_from_vec(&vec![1, 3, 5]));
}

#[test]
fn test_get_odd_values_from_array_into_iter() {
    let arr = [1, 2, 3];
    assert!(get_odd_values_from_array_into_iter(&arr));
    assert!(!get_odd_values_from_array_into_iter(&[2, 2, 2]));
}

#[test]
fn test_get_even_values_from_array_into_iter() {
    let arr = [1, 2, 3];
    assert!(get_even_values_from_array_into_iter(&arr));
    assert!(!get_even_values_from_array_into_iter(&[1, 3, 5]));
}
