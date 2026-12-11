mod deeply {
    pub mod nested {
        pub fn hello() -> String {
            String::from("Hello from deeply nested module")
        }

        pub fn add(left: i32, right: i32) -> i32 {
            left + right
        }

        pub fn multiply(value: i32, factor: i32) -> i32 {
            value * factor
        }

        pub fn format_greeting(name: &str) -> String {
            format!("Hello, {name}!")
        }
    }
}

use self::deeply::nested::{add as nested_add, hello};

pub fn function() {
    println!("called `function()`");
}

pub fn return_value_from_nested() -> String {
    hello()
}

pub fn use_grouped_import(left: i32, right: i32) -> i32 {
    nested_add(left, right)
}

pub fn use_scoped_import(value: i32, factor: i32) -> i32 {
    use self::deeply::nested::multiply;

    multiply(value, factor)
}

pub fn use_fully_qualified_path(name: &str) -> String {
    self::deeply::nested::format_greeting(name)
}
