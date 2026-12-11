mod visibility_module {
    pub struct OpenBox<T> {
        pub contents: T,
    }
    pub struct ClosedBox<T> {
        contents: T,
    }
    impl<T> ClosedBox<T> {
        pub fn new(contents: T) -> ClosedBox<T> {
            ClosedBox { contents }
        }

        pub fn contents(&self) -> &T {
            &self.contents
        }
    }
}
pub fn create_open_box() -> visibility_module::OpenBox<String> {
    visibility_module::OpenBox {
        contents: String::from("Hello"),
    }
}

pub fn create_closed_box_default() -> visibility_module::ClosedBox<i32> {
    visibility_module::ClosedBox::new(42)
}

pub fn create_closed_box() -> visibility_module::ClosedBox<i32> {
    visibility_module::ClosedBox::new(42)
}

pub fn create_closed_box_with_contents(contents: i32) -> visibility_module::ClosedBox<i32> {
    visibility_module::ClosedBox::new(contents)
}

pub fn create_open_box_with_contents(contents: String) -> visibility_module::OpenBox<String> {
    visibility_module::OpenBox { contents }
}
