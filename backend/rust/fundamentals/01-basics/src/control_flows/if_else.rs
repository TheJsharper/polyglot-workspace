pub fn example_if_else(condition: bool) -> &'static str {
    if condition {
        "Condition is true"
    } else {
        "Condition is false"
    }
}
pub fn example_if_else_short(condition: bool) -> &'static str {
    condition
        .then(|| "Condition is true")
        .unwrap_or("Condition is false")
}
pub fn get_big_number(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}
pub fn get_max(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}
pub fn get_min(a: i32, b: i32) -> i32 {
    if a < b { a } else { b }
}
pub fn get_biggest_of_three(a: i32, b: i32, c: i32) -> i32 {
    if a > b && a > c {
        a
    } else if b > c {
        b
    } else {
        c
    }
}
pub fn get_smallest_of_three(a: i32, b: i32, c: i32) -> i32 {
    if a < b && a < c {
        a
    } else if b < c {
        b
    } else {
        c
    }
}

pub fn get_biggest_of_four(a: i32, b: i32, c: i32, d: i32) -> i32 {
    if a > b && a > c && a > d {
        a
    } else if b > c && b > d {
        b
    } else if c > d {
        c
    } else {
        d
    }
}

pub fn get_smallest_of_four(a: i32, b: i32, c: i32, d: i32) -> i32 {
    if a < b && a < c && a < d {
        a
    } else if b < c && b < d {
        b
    } else if c < d {
        c
    } else {
        d
    }
}
