use basics::structures::*;

#[test]
fn test_create_person() {
    let person = create_person("Alice".to_string(), 30);
    assert_eq!(person.name, "Alice");
    assert_eq!(person.age, 30);
}

#[test]
fn test_create_pair() {
    let pair = create_pair(3, 4);
    assert_eq!(pair.0, 3);
    assert_eq!(pair.1, 4);
}

#[test]
fn test_create_point() {
    let point = create_point(5, 6);
    assert_eq!(point.x, 5);
    assert_eq!(point.y, 6);
}

#[test]
fn test_create_rectangle() {
    let top_left = create_point(1, 2);
    let bottom_right = create_point(3, 4);
    let rectangle = create_rectangle(top_left, bottom_right);
    assert_eq!(rectangle.top_left.x, 1);
    assert_eq!(rectangle.top_left.y, 2);
    assert_eq!(rectangle.bottom_right.x, 3);
    assert_eq!(rectangle.bottom_right.y, 4);
}

#[test]
fn test_print_rectangle() {
    let top_left = create_point(1, 2);
    let bottom_right = create_point(3, 4);
    let rectangle = create_rectangle(top_left, bottom_right);
    let rectangle_str = print_rectangle(&rectangle);
    assert_eq!(
        rectangle_str,
        "Rectangle { top_left: Point { x: 1, y: 2 }, bottom_right: Point { x: 3, y: 4 } }"
    );
}

#[test]
fn test_print_point() {
    let point = create_point(5, 6);
    let point_str = print_point(&point);
    assert_eq!(point_str, "Point { x: 5, y: 6 }");
}

#[test]
fn test_print_pair() {
    let pair = create_pair(3, 4);
    let pair_str = print_pair(&pair);
    assert_eq!(pair_str, "Pair(3, 4)");
}

#[test]
fn test_print_person() {
    let person = create_person("Alice".to_string(), 30);
    let person_str = print_person(&person);
    assert_eq!(person_str, "Person { name: Alice, age: 30 }");
}
#[test]
fn test_rect_area() {
    let top_left = create_point(1, 2);
    let bottom_right = create_point(4, 6);
    let rectangle = create_rectangle(top_left, bottom_right);
    let area = rect_area(&rectangle);
    assert_eq!(area, 12);
}

#[test]
fn test_square() {
    let top_left = create_point(1, 2);
    let size = 3.0;
    let rectangle = square(top_left, size);
    assert_eq!(rectangle.top_left.x, 1);
    assert_eq!(rectangle.top_left.y, 2);
    assert_eq!(rectangle.bottom_right.x, 4);
    assert_eq!(rectangle.bottom_right.y, 5);
}

#[test]
fn test_square_area() {
    let top_left = create_point(1, 2);
    let size = 3.0;
    let rectangle = square(top_left, size);
    let area = rect_area(&rectangle);
    assert_eq!(area, 9);
}

#[test]
fn test_square_print() {
    let top_left = create_point(1, 2);
    let size = 3.0;
    let rectangle = square(top_left, size);
    let rectangle_str = print_rectangle(&rectangle);
    assert_eq!(
        rectangle_str,
        "Rectangle { top_left: Point { x: 1, y: 2 }, bottom_right: Point { x: 4, y: 5 } }"
    );
}
