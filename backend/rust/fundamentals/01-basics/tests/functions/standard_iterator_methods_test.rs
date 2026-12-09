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
    let mut visited = 0;

    let found = find_until(&values, |value| {
        visited += 1;
        value == 2
    });

    assert_eq!(found, Some(&2));
    assert_eq!(visited, 2);
}
