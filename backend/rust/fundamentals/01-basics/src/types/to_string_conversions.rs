pub struct Circle {
    pub radius: f64,
}
impl std::fmt::Display for Circle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Circle with radius: {}", self.radius)
    }
}

pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}
impl std::fmt::Display for Rectangle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Rectangle with width: {} and height: {}",
            self.width, self.height
        )
    }
}
pub struct Square {
    pub side: f64,
}
impl std::fmt::Display for Square {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Square with side: {}", self.side)
    }
}

pub struct Person {
    pub name: String,
    pub age: u32,
    pub email: String,
    pub phone: String,
    pub address: String,
    pub city: String,
    pub country: String,
    pub occupation: String,
    pub company: String,
    pub is_employed: bool,
    pub height_cm: f64,
    pub weight_kg: f64,
}
impl std::fmt::Display for Person {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Person with name: {}, age: {}, email: {}, phone: {}, address: {}, city: {}, country: {}, occupation: {}, company: {}, employed: {}, height: {} cm, weight: {} kg",
            self.name,
            self.age,
            self.email,
            self.phone,
            self.address,
            self.city,
            self.country,
            self.occupation,
            self.company,
            self.is_employed,
            self.height_cm,
            self.weight_kg
        )
    }
}

pub struct Student {
    pub name: String,
    pub age: u32,
}
impl std::fmt::Display for Student {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Student with name: {} and age: {}", self.name, self.age)
    }
}
pub fn circle_to_string(circle: &Circle) -> String {
    format!("{}", circle.to_string())
}
pub fn print_circle(circle: &Circle) {
    println!("{}", circle.to_string());
}
pub fn rectangle_to_string(rectangle: &Rectangle) -> String {
    format!("{}", rectangle.to_string())
}
pub fn print_rectangle(rectangle: &Rectangle) {
    println!("{}", rectangle.to_string());
}
pub fn person_to_string(person: &Person) -> String {
    format!("{}", person.to_string())
}
pub fn print_person(person: &Person) {
    println!("{}", person.to_string());
}

pub fn square_to_string(square: &Square) -> String {
    format!("{}", square.to_string())
}
pub fn print_square(square: &Square) {
    println!("{}", square.to_string());
}

pub fn student_to_string(student: &Student) -> String {
    format!("{}", student.to_string())
}
pub fn print_student(student: &Student) {
    println!("{}", student.to_string());
}
