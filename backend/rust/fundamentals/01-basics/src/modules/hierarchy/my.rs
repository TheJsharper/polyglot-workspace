#[path = "nested/nested.rs"]
pub mod nested;

pub fn function() -> &'static str {
    "called my::function"
}

fn private_function() -> &'static str {
    "called my::private_function"
}

pub fn indirect_access() -> [&'static str; 2] {
    [function(), private_function()]
}
