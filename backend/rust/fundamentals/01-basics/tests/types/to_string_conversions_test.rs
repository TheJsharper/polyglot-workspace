use basics::types::*;

#[test]
fn test_circle_to_string() {
    let circle = Circle { radius: 5.0 };
    let circle_str = circle_to_string(&circle);
    assert_eq!(circle_str, "Circle with radius: 5");
}

#[test]
fn test_print_circle() {
    let circle = Circle { radius: 5.0 };
    print_circle(&circle);
}

#[test]
fn test_rectangle_to_string() {
    let rectangle = Rectangle {
        width: 4.0,
        height: 6.0,
    };
    let rectangle_str = rectangle_to_string(&rectangle);
    assert_eq!(rectangle_str, "Rectangle with width: 4 and height: 6");
}

#[test]
fn test_print_rectangle() {
    let rectangle = Rectangle {
        width: 4.0,
        height: 6.0,
    };
    print_rectangle(&rectangle);
}

#[test]
fn test_person_to_string() {
    let person = Person {
        name: "Alice".to_string(),
        age: 30,
        email: "alice@example.com".to_string(),
        phone: "555-0100".to_string(),
        address: "123 Main St".to_string(),
        city: "Springfield".to_string(),
        country: "USA".to_string(),
        occupation: "Engineer".to_string(),
        company: "Example Corp".to_string(),
        is_employed: true,
        height_cm: 170.0,
        weight_kg: 65.0,
    };
    let person_str = person_to_string(&person);
    assert_eq!(
        person_str,
        "Person with name: Alice, age: 30, email: alice@example.com, phone: 555-0100, address: 123 Main St, city: Springfield, country: USA, occupation: Engineer, company: Example Corp, employed: true, height: 170 cm, weight: 65 kg"
    );
}

#[test]
fn test_print_person() {
    let person = Person {
        name: "Alice".to_string(),
        age: 30,
        email: "alice@example.com".to_string(),
        phone: "555-0100".to_string(),
        address: "123 Main St".to_string(),
        city: "Springfield".to_string(),
        country: "USA".to_string(),
        occupation: "Engineer".to_string(),
        company: "Example Corp".to_string(),
        is_employed: true,
        height_cm: 170.0,
        weight_kg: 65.0,
    };
    print_person(&person);
}
#[test]
fn test_student_to_string() {
    let student = Student {
        name: "Bob".to_string(),
        age: 20,
    };
    let student_str = student_to_string(&student);
    assert_eq!(student_str, "Student with name: Bob and age: 20");
}

#[test]
fn test_print_student() {
    let student = Student {
        name: "Bob".to_string(),
        age: 20,
    };
    print_student(&student);
}
