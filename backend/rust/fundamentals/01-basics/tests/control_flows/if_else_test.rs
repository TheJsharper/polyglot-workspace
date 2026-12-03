use basics::control_flows::{self, if_else, loops};

#[test]
fn test_control_flow_exports() {
    assert_eq!(if_else::get_max(5, 10), 10);
    assert_eq!(if_else::get_min(5, 10), 5);
    assert_eq!(loops::get_max(5), 5);
    assert_eq!(loops::get_min(5), 1);
    assert_eq!(control_flows::get_big_number(5, 10), 10);
    assert_eq!(control_flows::get_sum(5), 15);
}

#[test]
fn test_if_else() {
    assert_eq!(if_else::get_max(5, 10), 10);
    assert_eq!(if_else::get_min(5, 10), 5);
}
#[test]
fn test_if_else_reverse() {
    assert_eq!(if_else::get_max(10, 5), 10);
    assert_eq!(if_else::get_min(10, 5), 5);
}
#[test]
fn test_if_else_equal() {
    assert_eq!(if_else::get_max(5, 5), 5);
    assert_eq!(if_else::get_min(5, 5), 5);
}
#[test]
fn test_get_biggest_of_three() {
    assert_eq!(if_else::get_biggest_of_three(5, 10, 7), 10);
    assert_eq!(if_else::get_biggest_of_three(10, 5, 7), 10);
    assert_eq!(if_else::get_biggest_of_three(7, 5, 10), 10);
}

#[test]
fn test_get_smallest_of_three() {
    assert_eq!(if_else::get_smallest_of_three(5, 10, 7), 5);
    assert_eq!(if_else::get_smallest_of_three(10, 5, 7), 5);
    assert_eq!(if_else::get_smallest_of_three(7, 5, 10), 5);
}

#[test]
fn test_get_biggest_of_four() {
    assert_eq!(if_else::get_biggest_of_four(5, 10, 7, 3), 10);
    assert_eq!(if_else::get_biggest_of_four(10, 5, 7, 3), 10);
    assert_eq!(if_else::get_biggest_of_four(7, 5, 10, 3), 10);
    assert_eq!(if_else::get_biggest_of_four(7, 5, 3, 10), 10);
}

#[test]
fn test_get_smallest_of_four() {
    assert_eq!(if_else::get_smallest_of_four(5, 10, 7, 3), 3);
    assert_eq!(if_else::get_smallest_of_four(10, 5, 7, 3), 3);
    assert_eq!(if_else::get_smallest_of_four(7, 5, 10, 3), 3);
    assert_eq!(if_else::get_smallest_of_four(7, 5, 3, 10), 3);
}
