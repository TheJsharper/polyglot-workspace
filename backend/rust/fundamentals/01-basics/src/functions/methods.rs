pub struct Point {
    pub x: f64,
    pub y: f64,
}

// Implementation block, all `Point` associated functions & methods go in here
impl Point {
    // This is an "associated function" because this function is associated with
    // a particular type, that is, Point.
    //
    // Associated functions don't need to be called with an instance.
    // These functions are generally used like constructors.
    fn origin() -> Point {
        Point { x: 0.0, y: 0.0 }
    }

    // Another associated function, taking two arguments:
    fn new(x: f64, y: f64) -> Point {
        Point { x: x, y: y }
    }
}
pub struct Rectangle {
    pub p1: Point,
    pub p2: Point,
}

impl Rectangle {
    // This is a method
    // `&self` is sugar for `self: &Self`, where `Self` is the type of the
    // caller object. In this case `Self` = `Rectangle`
    pub fn area(&self) -> f64 {
        // `self` gives access to the struct fields via the dot operator
        let Point { x: x1, y: y1 } = self.p1;
        let Point { x: x2, y: y2 } = self.p2;

        // `abs` is a `f64` method that returns the absolute value of the
        // caller
        ((x1 - x2) * (y1 - y2)).abs()
    }

    pub fn perimeter(&self) -> f64 {
        let Point { x: x1, y: y1 } = self.p1;
        let Point { x: x2, y: y2 } = self.p2;

        2.0 * ((x1 - x2).abs() + (y1 - y2).abs())
    }

    // This method requires the caller object to be mutable
    // `&mut self` desugars to `self: &mut Self`
    fn translate(&mut self, x: f64, y: f64) {
        self.p1.x += x;
        self.p2.x += x;

        self.p1.y += y;
        self.p2.y += y;
    }

    fn scale(&mut self, scale: f64) {
        self.p1.x *= scale;
        self.p1.y *= scale;
        self.p2.x *= scale;
        self.p2.y *= scale;
    }
}
// `Pair` owns resources: two heap allocated integers
pub struct Pair(Box<i32>, Box<i32>);

impl Pair {
    // This method "consumes" the resources of the caller object
    // `self` desugars to `self: Self`
    fn destroy(self) {
        // Destructure `self`
        let Pair(first, second) = self;

        println!("Destroying Pair({}, {})", first, second);

        // `first` and `second` go out of scope and get freed
    }
}

pub fn create_heap_pair(a: i32, b: i32) -> Pair {
    Pair(Box::new(a), Box::new(b))
}

pub fn destroy_heap_pair(pair: Pair) {
    pair.destroy();
}

pub fn create_rectangle(p1: Point, p2: Point) -> Rectangle {
    Rectangle { p1, p2 }
}

pub fn destroy_rectangle(_rect: Rectangle) {
    // In Rust, rectangles will be automatically destroyed when they go out of scope
    // So this function doesn't need to do anything explicitly
}

pub fn create_point(x: f64, y: f64) -> Point {
    Point::new(x, y)
}
pub fn destroy_point(_point: Point) {
    // In Rust, points will be automatically destroyed when they go out of scope
    // So this function doesn't need to do anything explicitly
}
pub fn create_rectangle_origin() -> Rectangle {
    Rectangle {
        p1: Point::origin(),
        p2: Point::origin(),
    }
}
pub fn destroy_rectangle_origin(_rect: Rectangle) {
    // In Rust, rectangles will be automatically destroyed when they go out of scope
    // So this function doesn't need to do anything explicitly
}
pub fn create_rectangle_with_points(p1: Point, p2: Point) -> Rectangle {
    Rectangle { p1, p2 }
}
pub fn destroy_rectangle_with_points(_rect: Rectangle) {
    // In Rust, rectangles will be automatically destroyed when they go out of scope
    // So this function doesn't need to do anything explicitly
}
pub fn create_rectangle_square(size: f64) -> Rectangle {
    Rectangle {
        p1: Point::origin(),
        p2: Point { x: size, y: size },
    }
}

pub fn destroy_rectangle_square(_rect: Rectangle) {
    // In Rust, rectangles will be automatically destroyed when they go out of scope
    // So this function doesn't need to do anything explicitly
}

pub fn create_rectangle_from_origin(p2: Point) -> Rectangle {
    Rectangle {
        p1: Point::origin(),
        p2,
    }
}

pub fn destroy_rectangle_from_origin(_rect: Rectangle) {
    // In Rust, rectangles will be automatically destroyed when they go out of scope
    // So this function doesn't need to do anything explicitly
}

pub fn create_rectangle_translated(rect: Rectangle, x: f64, y: f64) -> Rectangle {
    let mut new_rect = rect;
    new_rect.translate(x, y);
    new_rect
}

pub fn destroy_rectangle_translated(_rect: Rectangle) {
    // In Rust, rectangles will be automatically destroyed when they go out of scope
    // So this function doesn't need to do anything explicitly
}

pub fn create_rectangle_scaled(rect: Rectangle, scale: f64) -> Rectangle {
    let mut new_rect = rect;
    new_rect.scale(scale);
    new_rect
}

pub fn destroy_rectangle_scaled(_rect: Rectangle) {
    // In Rust, rectangles will be automatically destroyed when they go out of scope
    // So this function doesn't need to do anything explicitly
}

pub fn create_pair(p1: Point, p2: Point) -> (Point, Point) {
    (p1, p2)
}

pub fn destroy_pair(_pair: (Point, Point)) {
    // In Rust, points will be automatically destroyed when they go out of scope
    // So this function doesn't need to do anything explicitly
}
pub fn create_pair_from_origin(p2: Point) -> (Point, Point) {
    (Point::origin(), p2)
}

pub fn destroy_pair_from_origin(_pair: (Point, Point)) {
    // In Rust, points will be automatically destroyed when they go out of scope
    // So this function doesn't need to do anything explicitly
}

pub fn create_pair_boxed(p1: Point, p2: Point) -> (Box<Point>, Box<Point>) {
    (Box::new(p1), Box::new(p2))
}

pub fn destroy_pair_boxed(_pair: (Box<Point>, Box<Point>)) {
    // In Rust, boxed points will be automatically destroyed when they go out of scope
    // So this function doesn't need to do anything explicitly
}

pub fn create_pair_boxed_from_origin(p2: Point) -> (Box<Point>, Box<Point>) {
    (Box::new(Point::origin()), Box::new(p2))
}

pub fn destroy_pair_boxed_from_origin(_pair: (Box<Point>, Box<Point>)) {
    // In Rust, boxed points will be automatically destroyed when they go out of scope
    // So this function doesn't need to do anything explicitly
}
