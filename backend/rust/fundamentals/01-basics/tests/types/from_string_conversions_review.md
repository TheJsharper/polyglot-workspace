# From String Conversions - Review

The helpers in [from_string_conversions.rs](../../src/types/from_string_conversions.rs)
create circles and rectangles from strings or integer values. The
[integration tests](./from_string_conversions_test.rs) exercise all eight
helpers, including invalid strings and integer boundaries.

## How to use the helpers

Import the functions from `basics::types`. The implementation module itself
is private, so do not import through `basics::types::from_string_conversions`.

```rust
use basics::types::{
    parse_circle, parse_circle_from_parts, parse_circle_from_tuple,
    parse_rectangle_from_str,
};

fn example() -> Result<(), std::num::ParseIntError> {
    let circle = parse_circle(" 5 ")?;
    assert_eq!(circle.radius, 5);

    let rectangle = parse_rectangle_from_str("3, 4")?;
    assert_eq!((rectangle.width, rectangle.height), (3, 4));

    let circle = parse_circle_from_tuple((8,));
    assert_eq!(circle.radius, 8);

    let circle = parse_circle_from_parts(9);
    assert_eq!(circle.radius, 9);
    Ok(())
}
```

| Input | Rectangle | Circle |
|---|---|---|
| String | `parse_rectangle` or `parse_rectangle_from_str` | `parse_circle` or `parse_circle_from_str` |
| Tuple | `parse_rectangle_from_tuple((width, height))` | `parse_circle_from_tuple((radius,))` |
| Separate integers | `parse_rectangle_from_parts(width, height)` | `parse_circle_from_parts(radius)` |

String helpers return `Result<_, ParseIntError>`; handle errors with `?` or
`match` when input is not guaranteed to be valid. The tuple and parts helpers
accept `i32` values and return the shape directly.

## How string parsing works

Both shapes implement `FromStr`. The main string helpers call `s.parse()`,
which uses that implementation; the `_from_str` helpers delegate to the main
helpers.

- A circle string contains one `i32`, such as `"5"`. Surrounding whitespace is
  trimmed before parsing.
- A rectangle string contains exactly two comma-separated `i32` values, such
  as `"3, 4"`. Whitespace around each value is trimmed.
- Invalid integers return `ParseIntError`. If a rectangle has the wrong number
  of comma-separated parts, the implementation creates an `InvalidDigit`
  error rather than a dedicated shape-format error.

## How to run the tests

From `backend\rust\fundamentals`, run:

```powershell
cargo test --manifest-path 01-basics\Cargo.toml --test from_string_conversions_test
```

The command selects this integration-test target, rather than the whole
package. The latest focused run passed: **12 passed, 0 failed**.

To run the combined integration-test runner instead:

```powershell
cargo test --manifest-path 01-basics\Cargo.toml --test run_all
```

The runner lists test files explicitly, so new test files must also be added
to [run_all.rs](../run_all.rs). Running `cargo test` without `--test` runs the
combined runner as well as the separately registered test targets, so shared
tests run more than once.

## Test-by-test breakdown

| Test | Input and verification |
|---|---|
| `test_parse_rectangle_from_tuple` | `(3, 4)` produces width `3` and height `4`. |
| `test_parse_circle_from_tuple` | `(5,)` produces radius `5`; the comma makes this a one-element tuple. |
| `test_parse_rectangle_from_parts` | Separate values `6` and `7` become width and height. |
| `test_parse_circle_from_parts` | The value `8` becomes the radius. |
| `test_parse_rectangle_from_str` | `"9, 10"` parses to width `9` and height `10`. |
| `test_parse_circle_from_str` | `"11"` parses to radius `11`. |
| `test_parse_rectangle` | Whitespace and a negative width in `" \t-9 , 10\n"` parse correctly. |
| `test_parse_circle` | Whitespace and a negative radius in `" \t-11\n"` parse correctly. |
| `test_rectangle_parsing_rejects_invalid_input` | Both string helpers reject missing or extra parts, empty values, non-digits, and overflow, with the expected `IntErrorKind`. |
| `test_circle_parsing_rejects_invalid_input` | Both string helpers reject empty input, commas, non-digits, and overflow, with the expected `IntErrorKind`. |
| `test_construction_with_boundary_values` | Tuple and parts helpers preserve the tested minimum, maximum, zero, and negative values. |
| `test_parsing_boundary_values` | String helpers parse the tested `i32::MIN` and `i32::MAX` values without overflow. |

The tests inspect returned fields and error kinds. They call the public
helpers from an integration test instead of putting tests inside the source
module.

## Limits and gaps

- Dimensions are signed `i32` values: the helpers accept zero and negative
  values and do not enforce geometric validity.
- Integer values outside `-2147483648..=2147483647`, fractions, and nonnumeric
  input cannot be parsed. Tuple and parts helpers also accept only `i32`.
- Rectangle parsing requires exactly one comma separating two values. Its
  wrong-part-count error is `InvalidDigit`, so callers cannot distinguish
  that case from every other invalid-digit error by error kind alone.
- The tests cover representative valid, invalid, and boundary inputs, not
  every possible string. They exercise `FromStr` through the helpers rather
  than testing direct type-annotated `.parse()` calls.
- The parsing shapes are exported as `ParsedCircle` and `ParsedRectangle` to
  distinguish them from the `Circle` and `Rectangle` used by the separate
  string-formatting helpers. Passing this focused target alone does not
  establish that the whole package passes.
