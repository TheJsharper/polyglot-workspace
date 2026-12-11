use cargo_deps_demo::{dependency_values, parent_dependency_is_available};

#[test]
fn test_local_path_dependency_values() {
    assert_eq!(
        dependency_values(),
        [
            "loaded from hierarchy/file_demo.rs",
            "loaded from hierarchy/file_demo.rs + called my::nested::function",
            "loaded from hierarchy/folder_demo/nested_file.rs",
        ]
    );
}

#[test]
fn test_parent_dependency_is_available() {
    assert!(parent_dependency_is_available());
}
