use basics::modules::using_modules_simple_file::{my_module, run_examples};

#[test]
fn test_indirect_access() {
    assert_eq!(my_module::indirect_access_private(6), 12);
}

#[test]
fn test_public_functions_accept_parameters_and_return_values() {
    assert_eq!(my_module::function(4), 5);
    assert_eq!(my_module::public_function("Rust"), "Hello, Rust!");
    assert_eq!(my_module::nested::nested_function(3), 9);
    assert_eq!(my_module::nested::function(9), 8);
    assert_eq!(my_module::nested::call_private_function(7), 17);
}

#[test]
fn test_restricted_nested_functions_are_reachable_through_parent() {
    assert_eq!(my_module::call_public_function_in_my_mod(5), (25, 35));
}

#[test]
fn test_private_nested_functions_are_reachable_through_parent() {
    assert_eq!(my_module::call_private_nested(3), (12, 15));
}

#[test]
fn test_run_examples() {
    assert_eq!(run_examples(2, "Rust"), "Hello, Rust! 2 3 4 1 54 42");
}
