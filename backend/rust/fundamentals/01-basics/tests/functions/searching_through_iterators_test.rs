use basics::functions::searching_through_iterators::*;
#[test]
fn test_find_from_vec() {
    let vec = vec![1, 2, 3, 4, 5];
    assert_eq!(find_from_vec(&vec, 3), Some(3));
    assert_eq!(find_from_vec(&vec, 6), None);
}

#[test]
fn test_find_from_array() {
    let arr = [1, 2, 3, 4, 5];
    assert_eq!(find_from_array(&arr, 3), Some(3));
    assert_eq!(find_from_array(&arr, 6), None);
}

#[test]
fn test_find_from_slice() {
    let slice: &[i32] = &[1, 2, 3, 4, 5];
    assert_eq!(find_from_slice(slice, 3), Some(3));
    assert_eq!(find_from_slice(slice, 6), None);
}

#[test]
fn test_find_from_iter() {
    let iter = vec![1, 2, 3, 4, 5].into_iter();
    assert_eq!(find_from_iter(iter, 3), Some(3));
    let iter = vec![1, 2, 3, 4, 5].into_iter();
    assert_eq!(find_from_iter(iter, 6), None);
}

#[test]
fn test_find_position_from_vec() {
    let vec = vec![1, 2, 3, 4, 5];
    assert_eq!(find_position_from_vec(&vec, 3), Some(2));
    assert_eq!(find_position_from_vec(&vec, 6), None);
}

#[test]
fn test_find_position_from_array() {
    let arr = [1, 2, 3, 4, 5];
    assert_eq!(find_position_from_array(&arr, 3), Some(2));
    assert_eq!(find_position_from_array(&arr, 6), None);
}

#[test]
fn test_find_position_from_slice() {
    let slice: &[i32] = &[1, 2, 3, 4, 5];
    assert_eq!(find_position_from_slice(slice, 3), Some(2));
    assert_eq!(find_position_from_slice(slice, 6), None);
}

#[test]
fn test_find_position_from_iter() {
    let iter = vec![1, 2, 3, 4, 5].into_iter();
    assert_eq!(find_position_from_iter(iter, 3), Some(2));
    let iter = vec![1, 2, 3, 4, 5].into_iter();
    assert_eq!(find_position_from_iter(iter, 6), None);
}

#[test]
fn test_find_map_from_array() {
    let arr = [1, 2, 3, 4, 5];
    assert_eq!(
        find_map_from_array(&arr, |&x| if x == 3 { Some(x) } else { None }),
        Some(3)
    );
    assert_eq!(
        find_map_from_array(&arr, |&x| if x == 6 { Some(x) } else { None }),
        None
    );
}

#[test]
fn test_find_map_from_slice() {
    let slice: &[i32] = &[1, 2, 3, 4, 5];
    assert_eq!(
        find_map_from_slice(slice, |&x| if x == 3 { Some(x) } else { None }),
        Some(3)
    );
    assert_eq!(
        find_map_from_slice(slice, |&x| if x == 6 { Some(x) } else { None }),
        None
    );
}

#[test]
fn test_find_map_from_iter() {
    let iter = vec![1, 2, 3, 4, 5].into_iter();
    assert_eq!(
        find_map_from_iter(iter, |x| if x == 3 { Some(x) } else { None }),
        Some(3)
    );
    let iter = vec![1, 2, 3, 4, 5].into_iter();
    assert_eq!(
        find_map_from_iter(iter, |x| if x == 6 { Some(x) } else { None }),
        None
    );
}
