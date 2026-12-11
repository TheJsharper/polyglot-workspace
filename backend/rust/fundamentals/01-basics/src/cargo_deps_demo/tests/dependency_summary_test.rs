use cargo_deps_demo::dependency_values;

#[test]
fn test_dependency_summary_is_consistent() {
    let values = dependency_values();

    assert_eq!(values.len(), 3);
    assert!(values[0].contains("file_demo.rs"));
    assert!(values[1].contains("my::nested::function"));
    assert!(values[2].contains("nested_file.rs"));
}
