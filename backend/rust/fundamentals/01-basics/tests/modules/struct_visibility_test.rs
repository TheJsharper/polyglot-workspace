use basics::modules::struct_visibility;

#[test]
fn test_create_open_box() {
    let open_box = struct_visibility::create_open_box();
    assert_eq!(open_box.contents, "Hello");
}

#[test]
fn test_create_closed_box_default() {
    let closed_box = struct_visibility::create_closed_box_default();
    assert_eq!(*closed_box.contents(), 42);
}

#[test]
fn test_create_closed_box_with_contents() {
    let closed_box = struct_visibility::create_closed_box_with_contents(42);
    assert_eq!(*closed_box.contents(), 42);
}

#[test]
fn test_create_open_box_with_contents() {
    let open_box = struct_visibility::create_open_box_with_contents(String::from("Hello"));
    assert_eq!(open_box.contents, "Hello");
}
