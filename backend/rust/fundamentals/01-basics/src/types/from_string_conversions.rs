use std::num::ParseIntError;
use std::str::FromStr;
pub struct Circle {
    pub radius: i32,
}
impl FromStr for Circle {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().parse::<i32>() {
            Ok(radius) => Ok(Circle { radius }),
            Err(e) => Err(e),
        }
    }
}

pub struct Rectangle {
    pub width: i32,
    pub height: i32,
}
impl FromStr for Rectangle {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.trim().split(',').collect();
        if parts.len() != 2 {
            return Err("Invalid input".parse::<i32>().unwrap_err());
        }
        let width = parts[0].trim().parse::<i32>()?;
        let height = parts[1].trim().parse::<i32>()?;
        Ok(Rectangle { width, height })
    }
}

pub fn parse_rectangle(s: &str) -> Result<Rectangle, ParseIntError> {
    s.parse::<Rectangle>()
}

pub fn parse_rectangle_from_str(s: &str) -> Result<Rectangle, ParseIntError> {
    parse_rectangle(s)
}

pub fn parse_circle(s: &str) -> Result<Circle, ParseIntError> {
    s.parse::<Circle>()
}
pub fn parse_circle_from_str(s: &str) -> Result<Circle, ParseIntError> {
    parse_circle(s)
}

pub fn parse_rectangle_from_parts(width: i32, height: i32) -> Rectangle {
    Rectangle { width, height }
}

pub fn parse_rectangle_from_tuple(dimensions: (i32, i32)) -> Rectangle {
    Rectangle {
        width: dimensions.0,
        height: dimensions.1,
    }
}

pub fn parse_circle_from_tuple(dimensions: (i32,)) -> Circle {
    Circle {
        radius: dimensions.0,
    }
}

pub fn parse_circle_from_parts(radius: i32) -> Circle {
    Circle { radius }
}
