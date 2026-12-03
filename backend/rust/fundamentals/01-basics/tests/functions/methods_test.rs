use basics::functions::methods::*;
#[test]
fn test_create_point() {
    let point = create_point(1.0, 2.0);
    assert_eq!(point.x, 1.0);
    assert_eq!(point.y, 2.0);
}
#[test]
fn test_create_rectangle() {
    let rect = create_rectangle(create_point(0.0, 0.0), create_point(2.0, 3.0));
    assert_eq!(rect.area(), 6.0);
    assert_eq!(rect.perimeter(), 10.0);
}

#[test]
fn test_create_rectangle_origin() {
    let rect = create_rectangle_origin();
    assert_eq!(rect.p1.x, 0.0);
    assert_eq!(rect.p1.y, 0.0);
    assert_eq!(rect.p2.x, 0.0);
    assert_eq!(rect.p2.y, 0.0);
}
#[test]
fn test_create_rectangle_with_points() {
    let p1 = create_point(1.0, 1.0);
    let p2 = create_point(4.0, 5.0);
    let rect = create_rectangle_with_points(p1, p2);
    assert_eq!(rect.p1.x, 1.0);
    assert_eq!(rect.p1.y, 1.0);
    assert_eq!(rect.p2.x, 4.0);
    assert_eq!(rect.p2.y, 5.0);
}
#[test]
fn test_create_rectangle_square() {
    let rect = create_rectangle_square(3.0);
    assert_eq!(rect.p1.x, 0.0);
    assert_eq!(rect.p1.y, 0.0);
    assert_eq!(rect.p2.x, 3.0);
    assert_eq!(rect.p2.y, 3.0);
}
#[test]
fn test_create_rectangle_from_origin() {
    let p2 = create_point(4.0, 5.0);
    let rect = create_rectangle_from_origin(p2);
    assert_eq!(rect.p1.x, 0.0);
    assert_eq!(rect.p1.y, 0.0);
    assert_eq!(rect.p2.x, 4.0);
    assert_eq!(rect.p2.y, 5.0);
}
#[test]
fn test_create_rectangle_translated() {
    let rect = create_rectangle(create_point(0.0, 0.0), create_point(2.0, 3.0));
    let translated_rect = create_rectangle_translated(rect, 1.0, 1.0);
    assert_eq!(translated_rect.p1.x, 1.0);
    assert_eq!(translated_rect.p1.y, 1.0);
    assert_eq!(translated_rect.p2.x, 3.0);
    assert_eq!(translated_rect.p2.y, 4.0);
}
#[test]
fn test_create_rectangle_scaled() {
    let rect = create_rectangle(create_point(0.0, 0.0), create_point(2.0, 3.0));
    let scaled_rect = create_rectangle_scaled(rect, 2.0);
    assert_eq!(scaled_rect.p1.x, 0.0);
    assert_eq!(scaled_rect.p1.y, 0.0);
    assert_eq!(scaled_rect.p2.x, 4.0);
    assert_eq!(scaled_rect.p2.y, 6.0);
}
#[test]
fn test_create_pair() {
    let p1 = create_point(1.0, 2.0);
    let p2 = create_point(3.0, 4.0);
    let pair = create_pair(p1, p2);
    assert_eq!(pair.0.x, 1.0);
    assert_eq!(pair.0.y, 2.0);
    assert_eq!(pair.1.x, 3.0);
    assert_eq!(pair.1.y, 4.0);
}

#[test]
fn test_create_pair_from_origin() {
    let p2 = create_point(3.0, 4.0);
    let pair = create_pair_from_origin(p2);
    assert_eq!(pair.0.x, 0.0);
    assert_eq!(pair.0.y, 0.0);
    assert_eq!(pair.1.x, 3.0);
    assert_eq!(pair.1.y, 4.0);
}

#[test]
fn test_create_pair_boxed() {
    let p1 = create_point(1.0, 2.0);
    let p2 = create_point(3.0, 4.0);
    let pair = create_pair_boxed(p1, p2);
    assert_eq!(pair.0.x, 1.0);
    assert_eq!(pair.0.y, 2.0);
    assert_eq!(pair.1.x, 3.0);
    assert_eq!(pair.1.y, 4.0);
}

#[test]
fn test_create_pair_boxed_from_origin() {
    let p2 = create_point(3.0, 4.0);
    let pair = create_pair_boxed_from_origin(p2);
    assert_eq!(pair.0.x, 0.0);
    assert_eq!(pair.0.y, 0.0);
    assert_eq!(pair.1.x, 3.0);
    assert_eq!(pair.1.y, 4.0);
}

#[test]
fn test_destroy_helpers() {
    destroy_heap_pair(create_heap_pair(1, 2));
    destroy_point(create_point(1.0, 2.0));

    destroy_rectangle(create_rectangle(
        create_point(0.0, 0.0),
        create_point(2.0, 3.0),
    ));
    destroy_rectangle_origin(create_rectangle_origin());
    destroy_rectangle_with_points(create_rectangle_with_points(
        create_point(1.0, 1.0),
        create_point(2.0, 2.0),
    ));
    destroy_rectangle_square(create_rectangle_square(2.0));
    destroy_rectangle_from_origin(create_rectangle_from_origin(create_point(2.0, 3.0)));
    destroy_rectangle_translated(create_rectangle_translated(
        create_rectangle_origin(),
        1.0,
        1.0,
    ));
    destroy_rectangle_scaled(create_rectangle_scaled(create_rectangle_square(2.0), 0.5));

    destroy_pair(create_pair(create_point(1.0, 2.0), create_point(3.0, 4.0)));
    destroy_pair_from_origin(create_pair_from_origin(create_point(3.0, 4.0)));
    destroy_pair_boxed(create_pair_boxed(
        create_point(1.0, 2.0),
        create_point(3.0, 4.0),
    ));
    destroy_pair_boxed_from_origin(create_pair_boxed_from_origin(create_point(3.0, 4.0)));
}

#[test]
fn test_rectangle_measurements_are_absolute() {
    let rect = create_rectangle(create_point(3.0, 4.0), create_point(1.0, 1.0));

    assert_eq!(rect.area(), 6.0);
    assert_eq!(rect.perimeter(), 10.0);
}
