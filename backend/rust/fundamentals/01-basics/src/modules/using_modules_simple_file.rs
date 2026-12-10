pub mod my_module {
    fn private_function(value: i32) -> i32 {
        value * 2
    }

    pub fn function(value: i32) -> i32 {
        value + 1
    }

    pub fn public_function(name: &str) -> String {
        format!("Hello, {name}!")
    }

    pub fn indirect_access_private(value: i32) -> i32 {
        private_function(value)
    }

    pub mod nested {
        pub fn nested_function(value: i32) -> i32 {
            value * 3
        }

        pub fn function(value: i32) -> i32 {
            value - 1
        }

        #[allow(dead_code)]
        fn private_function(value: i32) -> i32 {
            value + 10
        }

        pub fn call_private_function(value: i32) -> i32 {
            private_function(value)
        }

        // Functions declared using `pub(in path)` syntax are only visible
        // within the given path. `path` must be a parent or ancestor module
        pub(in crate::modules::using_modules_simple_file::my_module) fn public_function_in_my_mod(
            value: i32,
        ) -> i32 {
            public_function_in_nested() + value
        }

        // Functions declared using `pub(self)` syntax are only visible within
        // the current module, which is the same as leaving them private
        pub(self) fn public_function_in_nested() -> i32 {
            20
        }

        // Functions declared using `pub(super)` syntax are only visible within
        // the parent module
        pub(super) fn public_function_in_super_mod(value: i32) -> i32 {
            value + 30
        }
    }

    pub fn call_public_function_in_my_mod(value: i32) -> (i32, i32) {
        (
            nested::public_function_in_my_mod(value),
            nested::public_function_in_super_mod(value),
        )
    }

    // pub(crate) makes functions visible only within the current crate
    pub(crate) fn public_function_in_crate(value: i32) -> i32 {
        value + 40
    }

    // Nested modules follow the same rules for visibility
    mod private_nested {
        pub fn function(value: i32) -> i32 {
            value * 4
        }

        // Private parent items will still restrict the visibility of a child item,
        // even if it is declared as visible within a bigger scope.
        pub(crate) fn restricted_function(value: i32) -> i32 {
            value * 5
        }
    }

    pub fn call_private_nested(value: i32) -> (i32, i32) {
        (
            private_nested::function(value),
            private_nested::restricted_function(value),
        )
    }
}

fn function(value: i32) -> i32 {
    value
}

pub fn run_examples(value: i32, name: &str) -> String {
    // Modules allow disambiguation between items that have the same name.
    let outer = function(value);
    let module = my_module::function(value);

    // Public items, including those inside nested modules, can be
    // accessed from outside the parent module.
    let indirect = my_module::indirect_access_private(value);
    let nested = my_module::nested::function(value);
    let (module_restricted, super_restricted) = my_module::call_public_function_in_my_mod(value);

    // pub(crate) items can be called from anywhere in the same crate
    let crate_result = my_module::public_function_in_crate(value);

    // pub(in path) items can only be called from within the module specified
    // Error! function `public_function_in_my_mod` is private
    //my_module::nested::public_function_in_my_mod();
    // TODO ^ Try uncommenting this line

    // Private items of a module cannot be directly accessed, even if
    // nested in a public module:

    // Error! `private_function` is private
    //my_module::private_function();
    // TODO ^ Try uncommenting this line

    // Error! `private_function` is private
    //my_module::nested::private_function();
    // TODO ^ Try uncommenting this line

    // Error! `private_nested` is a private module
    //my_module::private_nested::function();
    // TODO ^ Try uncommenting this line

    // Error! `private_nested` is a private module
    //my_module::private_nested::restricted_function();
    // TODO ^ Try uncommenting this line

    format!(
        "{} {} {} {} {} {} {}",
        my_module::public_function(name),
        outer,
        module,
        indirect,
        nested,
        module_restricted + super_restricted,
        crate_result
    )
}
