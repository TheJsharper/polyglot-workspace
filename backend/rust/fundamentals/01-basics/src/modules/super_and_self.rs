pub fn function() -> &'static str {
    "function"
}

mod cool {
    pub fn function() -> &'static str {
        "cool::function"
    }
}

pub mod my {
    fn function() -> &'static str {
        "my::function"
    }

    mod cool {
        pub fn function() -> &'static str {
            "my::cool::function"
        }
    }

    pub fn call_with_self() -> &'static str {
        self::function()
    }

    pub fn call_unqualified() -> &'static str {
        function()
    }

    pub fn call_nested_with_self() -> &'static str {
        self::cool::function()
    }

    pub fn call_parent_with_super() -> &'static str {
        super::function()
    }

    pub fn call_parent_module_with_crate() -> &'static str {
        use crate::modules::super_and_self::cool::function as root_function;

        root_function()
    }

    pub fn indirect_call() -> [&'static str; 5] {
        [
            call_with_self(),
            call_unqualified(),
            call_nested_with_self(),
            call_parent_with_super(),
            call_parent_module_with_crate(),
        ]
    }
}

pub fn main() -> [&'static str; 5] {
    my::indirect_call()
}
