use basics::modules::use_declaration;

#[test]
fn test_return_value_from_nested() {
    assert_eq!(
        use_declaration::return_value_from_nested(),
        "Hello from deeply nested module"
    );
}

#[test]
fn test_grouped_import_with_alias() {
    assert_eq!(use_declaration::use_grouped_import(4, 7), 11);
}

#[test]
fn test_function_scoped_import() {
    assert_eq!(use_declaration::use_scoped_import(6, 3), 18);
}

#[test]
fn test_fully_qualified_path() {
    assert_eq!(
        use_declaration::use_fully_qualified_path("Rust"),
        "Hello, Rust!"
    );
}
