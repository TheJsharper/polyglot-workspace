use basics::modules::hierarchy::{file_demo, folder_demo};

pub fn dependency_values() -> [String; 3] {
    [
        file_demo::describe_file_module().to_string(),
        file_demo::combine_with_nested_module(),
        folder_demo::nested_file::describe_nested_file().to_string(),
    ]
}

pub fn parent_dependency_is_available() -> bool {
    !dependency_values().iter().any(String::is_empty)
}

#[cfg(test)]
mod tests {
    use super::dependency_values;

    #[test]
    fn dependency_values_have_expected_count() {
        assert_eq!(dependency_values().len(), 3);
    }
}
