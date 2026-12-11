use basics::modules::super_and_self;

#[test]
fn test_indirect_call() {
    assert_eq!(
        super_and_self::my::indirect_call(),
        [
            "my::function",
            "my::function",
            "my::cool::function",
            "function",
            "cool::function",
        ]
    );
}

#[test]
fn test_main() {
    assert_eq!(super_and_self::main(), super_and_self::my::indirect_call());
}

#[test]
fn test_function() {
    assert_eq!(super_and_self::function(), "function");
}

#[test]
fn test_self_path() {
    assert_eq!(super_and_self::my::call_with_self(), "my::function");
    assert_eq!(super_and_self::my::call_unqualified(), "my::function");
}

#[test]
fn test_nested_self_path() {
    assert_eq!(
        super_and_self::my::call_nested_with_self(),
        "my::cool::function"
    );
}

#[test]
fn test_super_path() {
    assert_eq!(super_and_self::my::call_parent_with_super(), "function");
}

#[test]
fn test_crate_path_with_import() {
    assert_eq!(
        super_and_self::my::call_parent_module_with_crate(),
        "cool::function"
    );
}
