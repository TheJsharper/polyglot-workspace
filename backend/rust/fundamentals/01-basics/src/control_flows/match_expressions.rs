pub fn get_day_name(day: u8) -> &'static str {
    match day {
        1 => "Monday",
        2 => "Tuesday",
        3 => "Wednesday",
        4 => "Thursday",
        5 => "Friday",
        6 => "Saturday",
        7 => "Sunday",
        _ => "Invalid day",
    }
}

pub fn get_month_name(month: u8) -> &'static str {
    match month {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        12 => "December",
        _ => "Invalid month",
    }
}
pub fn get_first_prime_of(n: u32) -> u32 {
    match n {
        1 => 2,
        2 => 2,
        3 => 3,
        4 => 5,
        5 => 5,
        6 => 7,
        7 => 7,
        8 => 11,
        9 => 11,
        10 => 11,
        _ => 2, // Default to the first prime if n is not in the range 1-10
    }
}

pub fn is_prime(n: u32) -> bool {
    match n {
        2 | 3 | 5 | 7 | 11 => true,
        _ => false,
    }
}

pub fn is_composite(n: u32) -> bool {
    match n {
        4 | 6 | 8 | 9 | 10 => true,
        _ => false,
    }
}

pub fn describe_triple(triple: (i32, i32, i32)) -> String {
    match triple {
        (0, y, z) => format!("First is `0`, `y` is {:?}, and `z` is {:?}", y, z),
        (1, ..) => String::from("First is `1` and the rest doesn't matter"),
        (.., 2) => String::from("last is `2` and the rest doesn't matter"),
        (3, .., 4) => String::from("First is `3`, last is `4`, and the rest doesn't matter"),
        _ => String::from("It doesn't matter what they are"),
    }
}

pub fn describe_array(array: [i32; 3]) -> String {
    match array {
        [0, second, third] => {
            format!("array[0] = 0, array[1] = {second}, array[2] = {third}")
        }
        [1, _, third] => {
            format!("array[0] = 1, array[2] = {third} and array[1] was ignored")
        }
        [-1, second, ..] => {
            format!("array[0] = -1, array[1] = {second} and all the other ones were ignored")
        }
        [3, second, tail @ ..] => {
            format!("array[0] = 3, array[1] = {second} and the other elements were {tail:?}")
        }
        [first, middle @ .., last] => {
            format!("array[0] = {first}, middle = {middle:?}, array[2] = {last}")
        }
    }
}

pub enum Color {
    Red,
    Blue,
    Green,
    RGB(u32, u32, u32),
    HSV(u32, u32, u32),
    HSL(u32, u32, u32),
    CMY(u32, u32, u32),
    CMYK(u32, u32, u32, u32),
}

pub fn describe_color(color: Color) -> String {
    match color {
        Color::Red => String::from("The color is Red!"),
        Color::Blue => String::from("The color is Blue!"),
        Color::Green => String::from("The color is Green!"),
        Color::RGB(r, g, b) => format!("Red: {r}, green: {g}, and blue: {b}!"),
        Color::HSV(h, s, v) => format!("Hue: {h}, saturation: {s}, value: {v}!"),
        Color::HSL(h, s, l) => format!("Hue: {h}, saturation: {s}, lightness: {l}!"),
        Color::CMY(c, m, y) => format!("Cyan: {c}, magenta: {m}, yellow: {y}!"),
        Color::CMYK(c, m, y, k) => {
            format!("Cyan: {c}, magenta: {m}, yellow: {y}, key (black): {k}!")
        }
    }
}

pub fn example_matching_references(reference: &i32) -> (i32, i32, i32, i32) {
    let destructured = match reference {
        &value => value,
    };
    let dereferenced = match *reference {
        value => value,
    };

    let value = 5;
    let mut mut_value = 6;

    let borrowed = match value {
        ref r => *r,
    };
    match mut_value {
        ref mut m => *m += 10,
    }

    (destructured, dereferenced, borrowed, mut_value)
}

#[derive(Clone, Copy, Debug)]
pub struct Foo {
    pub x: (u32, u32),
    pub y: u32,
}

pub fn example_matching_structs(foo: Foo) -> String {
    let match_description = match foo {
        Foo { x: (1, b), y } => format!("First of x is 1, b = {b}, y = {y}"),
        Foo { y: 2, x: i } => format!("y is 2, i = {i:?}"),
        Foo { y, .. } => format!("y = {y}, we don't care about x"),
    };

    struct Bar {
        foo: Foo,
    }

    let Foo { x: x0, y: y0 } = foo;
    let bar = Bar { foo };
    let Bar {
        foo: Foo {
            x: nested_x,
            y: nested_y,
        },
    } = bar;

    format!(
        "{match_description}; Outside: x0 = {x0:?}, y0 = {y0}; Nested: x = {nested_x:?}, y = {nested_y}"
    )
}

#[derive(Clone, Copy, Debug)]
pub enum Temperature {
    Celsius(i32),
    Fahrenheit(i32),
}

pub fn example_matching_guards(temperature: Temperature) -> String {
    match temperature {
        Temperature::Celsius(t) if t > 30 => format!("{t}C is above 30 Celsius"),
        Temperature::Celsius(t) => format!("{t}C is equal to or below 30 Celsius"),
        Temperature::Fahrenheit(t) if t > 86 => format!("{t}F is above 86 Fahrenheit"),
        Temperature::Fahrenheit(t) => format!("{t}F is equal to or below 86 Fahrenheit"),
    }
}

pub fn describe_guarded_u8(number: u8) -> &'static str {
    match number {
        i if i == 0 => "Zero",
        i if i > 0 => "Greater than zero",
        _ => unreachable!("u8 values are either zero or greater than zero"),
    }
}

pub fn describe_age(age: u32) -> String {
    match age {
        0 => String::from("I haven't celebrated my first birthday yet"),
        n @ (1 | 7 | 15 | 13) => format!("A notable age was matched: {n}"),
        n @ 1..=12 => format!("I'm a child of age {n}"),
        n @ 13..=19 => format!("I'm a teen of age {n}"),
        n => format!("I'm an old person of age {n}"),
    }
}

pub fn describe_some_number(number: Option<u32>) -> String {
    match number {
        Some(n @ 42) => format!("The Answer: {n}!"),
        Some(n) => format!("Not interesting... {n}"),
        None => String::from("No number provided"),
    }
}

pub fn describe_optional_number(optional: Option<i32>) -> Option<String> {
    if let Some(value) = optional {
        return Some(format!("This is a really long string and `{value:?}`"));
    }

    None
}

pub fn describe_if_let_number(number: Option<i32>) -> Option<String> {
    if let Some(value) = number {
        Some(format!("Matched {value:?}!"))
    } else {
        None
    }
}

pub fn describe_if_let_with_else(letter: Option<i32>) -> String {
    if let Some(value) = letter {
        format!("Matched {value:?}!")
    } else {
        String::from("Didn't match a number. Let's go with a letter!")
    }
}

pub fn describe_if_let_chain(emoticon: Option<i32>, i_like_letters: bool) -> String {
    if let Some(value) = emoticon {
        format!("Matched {value:?}!")
    } else if i_like_letters {
        String::from("Didn't match a number. Let's go with a letter!")
    } else {
        String::from("I don't like letters. Let's go with an emoticon :)!")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FooVariant {
    Bar,
    Baz,
    Qux(u32),
}

pub fn describe_if_let_enum(value: FooVariant) -> Option<String> {
    if let FooVariant::Bar = value {
        return Some(String::from("value is Foo::Bar"));
    }

    if let FooVariant::Qux(value @ 100) = value {
        return Some(format!("value is Foo::Qux({value}) and is one hundred"));
    }

    if let FooVariant::Qux(value) = value {
        return Some(format!("value is Foo::Qux({value})"));
    }

    None
}

pub fn describe_if_let_unit_enum(value: FooVariant) -> Option<String> {
    if let FooVariant::Bar = value {
        Some(String::from("value is foobar"))
    } else {
        None
    }
}

pub fn describe_while_let(mut optional: Option<u32>) -> Vec<String> {
    let mut descriptions = Vec::new();

    while let Some(value) = optional {
        if value > 9 {
            descriptions.push(String::from("Greater than 9, quit!"));
            optional = None;
        } else {
            descriptions.push(format!("`i` is `{value:?}`. Try again."));
            optional = Some(value + 1);
        }
    }

    descriptions
}
