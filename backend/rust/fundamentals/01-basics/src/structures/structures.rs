#[derive(Debug, PartialEq, Clone)]
pub struct Person {
    pub name: String,
    pub age: u8,
}
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Pair(pub i32, pub i32);

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Rectangle {
    pub top_left: Point,
    pub bottom_right: Point,
}
pub fn create_rectangle(top_left: Point, bottom_right: Point) -> Rectangle {
    Rectangle {
        top_left,
        bottom_right,
    }
}
pub fn create_person(name: String, age: u8) -> Person {
    Person { name, age }
}
pub fn create_pair(a: i32, b: i32) -> Pair {
    Pair(a, b)
}
pub fn create_point(x: i32, y: i32) -> Point {
    Point { x, y }
}

pub fn print_point(point: &Point) -> String {
    format!("Point {{ x: {}, y: {} }}", point.x, point.y)
}
pub fn print_pair(pair: &Pair) -> String {
    format!("Pair({}, {})", pair.0, pair.1)
}
pub fn print_person(person: &Person) -> String {
    format!("Person {{ name: {}, age: {} }}", person.name, person.age)
}
pub fn print_rectangle(rectangle: &Rectangle) -> String {
    format!(
        "Rectangle {{ top_left: {}, bottom_right: {} }}",
        print_point(&rectangle.top_left),
        print_point(&rectangle.bottom_right)
    )
}

pub fn rect_area(rectangle: &Rectangle) -> i32 {
    let Rectangle {
        top_left: Point { x: x1, y: y1 },
        bottom_right: Point { x: x2, y: y2 },
    } = rectangle;

    (x2 - x1).abs() * (y2 - y1).abs()
}

pub fn square(top_left: Point, size: f32) -> Rectangle {
    let size = size as i32;
    Rectangle {
        top_left,
        bottom_right: Point {
            x: top_left.x + size,
            y: top_left.y + size,
        },
    }
}


