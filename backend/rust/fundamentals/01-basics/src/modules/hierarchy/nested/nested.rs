mod inaccessible;

pub fn function() -> &'static str {
    "called my::nested::function"
}
#[allow(dead_code)]
fn private_function() -> &'static str {
    "called my::nested::private_function"
}

pub fn indirect_private_access() -> [&'static str; 2] {
    [function(), private_function()]
}

pub fn indirect_inaccessible_access() -> &'static str {
    inaccessible::public_function()
}
