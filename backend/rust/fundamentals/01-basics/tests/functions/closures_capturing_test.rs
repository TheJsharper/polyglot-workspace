use basics::functions::closures_capturing::*;

#[test]
fn test_get_capturing_closure() {
    let closure = get_capturing_closure(5);
    assert_eq!(closure(3), 8);
}

#[test]
fn test_get_capturing_closure_multi_param() {
    let closure = get_capturing_closure_multi_param(5);
    assert_eq!(closure(3, 2), 10);
}

#[test]
fn test_get_capturing_from_param() {
    let closure = get_capturing_from_param("red".to_string());
    assert_eq!(closure(), "red");
}

#[test]
fn test_get_capturing_from_param_ref() {
    let color = "blue".to_string();
    let closure = get_capturing_from_param_ref(&color);
    assert_eq!(closure(), "blue");
}

#[test]
fn test_get_capturing_from_param_ref_multi() {
    let color = "green".to_string();
    let closure = get_capturing_from_param_ref_multi(&color);
    assert_eq!(closure(), "green");
}

#[test]
fn test_get_capturing_from_param_ref_multi_move() {
    let color = "yellow".to_string();
    let closure = get_capturing_from_param_ref_multi_move(&color);
    assert_eq!(closure(), "yellow");
}

#[test]
fn test_get_capturing_from_param_reborrow() {
    let color = "purple".to_string();
    let closure = get_capturing_from_param_reborrow(&color);
    assert_eq!(closure(), "purple");
}

#[test]
fn test_get_capturing_from_param_mut_count() {
    let mut count = 5;
    let closure = get_capturing_from_param_mut_count(&mut count);
    assert_eq!(closure(), "5");
}

#[test]
fn test_get_capturing_from_param_mut_count_ref() {
    let mut count = 5;
    let closure = get_capturing_from_param_mut_count_ref(&mut count);
    assert_eq!(closure(), "6");
}

#[test]
fn test_get_capturing_from_param_mut_count_ref_multi() {
    let mut count = 5;
    let closure = get_capturing_from_param_mut_count_ref_multi(&mut count);
    assert_eq!(closure(), "7");
}
#[test]
fn test_get_capturing_from_param_mut_count_ref_multi_move() {
    let mut count = 5;
    let closure = get_capturing_from_param_mut_count_ref_multi_move(&mut count);
    assert_eq!(closure(), "7");
}

#[test]
fn test_get_mutable_counter_closure() {
    let mut count = 0;
    {
        let mut increment = get_mutable_counter_closure(&mut count);
        assert_eq!(increment(), 1);
        assert_eq!(increment(), 2);
        assert_eq!(increment(), 3);
    }

    assert_eq!(count, 3);
}

#[test]
fn test_get_consuming_closure() {
    let consume = get_consuming_closure(Box::new(3));

    let value = consume();

    assert_eq!(*value, 3);
}

#[test]
fn test_get_contains_closure() {
    let contains = get_contains_closure(vec![1, 2, 3]);

    assert!(contains(&1));
    assert!(!contains(&4));
    assert!(contains(&3));
}
