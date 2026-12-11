use basics::modules::hierarchy::my;

#[test]
fn test_my_functions() {
    assert_eq!(my::function(), "called my::function");
    let indirect = my::indirect_access();
    assert_eq!(indirect[0], "called my::function");
    assert_eq!(indirect[1], "called my::private_function");
}

#[test]
fn test_nested_functions_and_private_wrappers() {
    assert_eq!(my::nested::function(), "called my::nested::function");
    assert_eq!(
        my::nested::indirect_private_access(),
        [
            "called my::nested::function",
            "called my::nested::private_function",
        ]
    );
    assert_eq!(
        my::nested::indirect_inaccessible_access(),
        "called my::nested::inaccessible::public_function"
    );
}

#[test]
fn test_file_module_and_cross_file_access() {
    use basics::modules::hierarchy::file_demo;

    assert_eq!(
        file_demo::describe_file_module(),
        "loaded from hierarchy/file_demo.rs"
    );
    assert_eq!(
        file_demo::combine_with_nested_module(),
        "loaded from hierarchy/file_demo.rs + called my::nested::function"
    );
}

#[test]
fn test_folder_module_and_nested_file() {
    use basics::modules::hierarchy::folder_demo;

    assert_eq!(
        folder_demo::describe_folder_module(),
        "loaded from hierarchy/folder_demo/mod.rs"
    );
    assert_eq!(
        folder_demo::nested_file::describe_nested_file(),
        "loaded from hierarchy/folder_demo/nested_file.rs"
    );
    assert_eq!(
        folder_demo::indirect_private_access(),
        "private file in hierarchy/folder_demo/private_tools.rs"
    );
}

#[test]
fn test_split_file_collects_across_hierarchy() {
    use basics::modules::hierarchy::split;

    assert_eq!(
        split::collect_across_files(),
        [
            "split",
            "called my::function",
            "called my::function",
            "called my::private_function",
            "called my::nested::function",
            "called my::nested::inaccessible::public_function",
        ]
    );
}
