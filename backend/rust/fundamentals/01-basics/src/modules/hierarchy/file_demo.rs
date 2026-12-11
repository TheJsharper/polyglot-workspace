pub fn describe_file_module() -> &'static str {
    "loaded from hierarchy/file_demo.rs"
}

pub fn combine_with_nested_module() -> String {
    format!(
        "{} + {}",
        describe_file_module(),
        super::my::nested::function()
    )
}
