pub enum Color {
    Red,
    Green,
    Blue,
}
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}
pub enum WebEvent {
    PageLoad,
    PageUnload,
    Click { x: i32, y: i32 },
    KeyPress(char),
    Load,
    Resize,
}
pub enum VeryVerboseEnumOfThingsToDoWithNumbers {
    Add,
    Subtract,
}

// Creates a type alias
pub type Operations = VeryVerboseEnumOfThingsToDoWithNumbers;
pub fn print_color(color: &Color) -> String {
    match color {
        Color::Red => "Red".to_string(),
        Color::Green => "Green".to_string(),
        Color::Blue => "Blue".to_string(),
    }
}
pub fn print_direction(direction: &Direction) -> String {
    match direction {
        Direction::Up => "Up".to_string(),
        Direction::Down => "Down".to_string(),
        Direction::Left => "Left".to_string(),
        Direction::Right => "Right".to_string(),
    }
}
pub fn print_web_event(event: &WebEvent) -> String {
    match event {
        WebEvent::PageLoad => "PageLoad".to_string(),
        WebEvent::PageUnload => "PageUnload".to_string(),
        WebEvent::Click { x, y } => format!("Click at ({}, {})", x, y),
        WebEvent::KeyPress(c) => format!("KeyPress({})", c),
        WebEvent::Load => "Load".to_string(),
        WebEvent::Resize => "Resize".to_string(),
    }
}
pub fn print_operation(op: &Operations) -> String {
    match op {
        Operations::Add => "Add".to_string(),
        Operations::Subtract => "Subtract".to_string(),
    }
}

pub fn print_very_verbose_enum(op: &VeryVerboseEnumOfThingsToDoWithNumbers) -> String {
    match op {
        VeryVerboseEnumOfThingsToDoWithNumbers::Add => "Add".to_string(),
        VeryVerboseEnumOfThingsToDoWithNumbers::Subtract => "Subtract".to_string(),
    }
}

pub fn print_operations(op: &Operations) -> String {
    match op {
        Operations::Add => "Add".to_string(),
        Operations::Subtract => "Subtract".to_string(),
    }
}
