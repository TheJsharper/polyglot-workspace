use basics::types::{
    parse_circle, parse_circle_from_parts, parse_circle_from_str, parse_circle_from_tuple,
    parse_rectangle, parse_rectangle_from_parts, parse_rectangle_from_str,
    parse_rectangle_from_tuple,
};
use std::num::IntErrorKind;

#[test]
fn test_parse_rectangle_from_tuple() {
    let rect = parse_rectangle_from_tuple((3, 4));
    assert_eq!(rect.width, 3);
    assert_eq!(rect.height, 4);
}

#[test]
fn test_parse_circle_from_tuple() {
    let circle = parse_circle_from_tuple((5,));
    assert_eq!(circle.radius, 5);
}

#[test]
fn test_parse_rectangle_from_parts() {
    let rect = parse_rectangle_from_parts(6, 7);
    assert_eq!(rect.width, 6);
    assert_eq!(rect.height, 7);
}

#[test]
fn test_parse_circle_from_parts() {
    let circle = parse_circle_from_parts(8);
    assert_eq!(circle.radius, 8);
}
#[test]
fn test_parse_rectangle_from_str() {
    let rect = parse_rectangle_from_str("9, 10").unwrap();
    assert_eq!(rect.width, 9);
    assert_eq!(rect.height, 10);
}

#[test]
fn test_parse_circle_from_str() {
    let circle = parse_circle_from_str("11").unwrap();
    assert_eq!(circle.radius, 11);
}

#[test]
fn test_parse_rectangle() {
    let rect = parse_rectangle(" \t-9 , 10\n").unwrap();
    assert_eq!(rect.width, -9);
    assert_eq!(rect.height, 10);
}

#[test]
fn test_parse_circle() {
    let circle = parse_circle(" \t-11\n").unwrap();
    assert_eq!(circle.radius, -11);
}

#[test]
fn test_rectangle_parsing_rejects_invalid_input() {
    let cases = [
        ("", IntErrorKind::InvalidDigit),
        ("1", IntErrorKind::InvalidDigit),
        ("1,2,3", IntErrorKind::InvalidDigit),
        (",2", IntErrorKind::Empty),
        ("1,", IntErrorKind::Empty),
        ("x,2", IntErrorKind::InvalidDigit),
        ("1,x", IntErrorKind::InvalidDigit),
        ("2147483648,1", IntErrorKind::PosOverflow),
        ("1,-2147483649", IntErrorKind::NegOverflow),
    ];

    for (input, expected) in cases {
        let error = parse_rectangle(input)
            .err()
            .expect("expected a parse error");
        assert_eq!(error.kind(), &expected, "input: {input:?}");

        let error = parse_rectangle_from_str(input)
            .err()
            .expect("expected a parse error");
        assert_eq!(error.kind(), &expected, "input: {input:?}");
    }
}

#[test]
fn test_circle_parsing_rejects_invalid_input() {
    let cases = [
        ("", IntErrorKind::Empty),
        ("  ", IntErrorKind::Empty),
        ("1,2", IntErrorKind::InvalidDigit),
        ("x", IntErrorKind::InvalidDigit),
        ("2147483648", IntErrorKind::PosOverflow),
        ("-2147483649", IntErrorKind::NegOverflow),
    ];

    for (input, expected) in cases {
        let error = parse_circle(input).err().expect("expected a parse error");
        assert_eq!(error.kind(), &expected, "input: {input:?}");

        let error = parse_circle_from_str(input)
            .err()
            .expect("expected a parse error");
        assert_eq!(error.kind(), &expected, "input: {input:?}");
    }
}

#[test]
fn test_construction_with_boundary_values() {
    let rect = parse_rectangle_from_tuple((i32::MIN, i32::MAX));
    assert_eq!((rect.width, rect.height), (i32::MIN, i32::MAX));
    let rect = parse_rectangle_from_parts(0, -1);
    assert_eq!((rect.width, rect.height), (0, -1));

    assert_eq!(parse_circle_from_tuple((i32::MIN,)).radius, i32::MIN);
    assert_eq!(parse_circle_from_parts(i32::MAX).radius, i32::MAX);
}

#[test]
fn test_parsing_boundary_values() {
    let rect = parse_rectangle_from_str("-2147483648, 2147483647").unwrap();
    assert_eq!((rect.width, rect.height), (i32::MIN, i32::MAX));
    assert_eq!(
        parse_circle_from_str("-2147483648").unwrap().radius,
        i32::MIN
    );
    assert_eq!(parse_circle("2147483647").unwrap().radius, i32::MAX);
}
