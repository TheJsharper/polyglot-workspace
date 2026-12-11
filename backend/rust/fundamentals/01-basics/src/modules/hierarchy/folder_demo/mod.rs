mod private_tools;

pub mod nested_file;

pub fn describe_folder_module() -> &'static str {
    "loaded from hierarchy/folder_demo/mod.rs"
}

pub fn indirect_private_access() -> &'static str {
    private_tools::describe_private_file()
}
