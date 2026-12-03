# To String Conversions - Review

The eight tests in [to_string_conversions_test.rs](./to_string_conversions_test.rs)
exercise four types: `Circle`, `Rectangle`, `Person`, and `Student`. Four tests
compare the exact returned string; four call the corresponding print function
to check that it completes without panicking.

## What are `Display` and `ToString`?

[`Display`](https://doc.rust-lang.org/std/fmt/trait.Display.html) defines a
type's user-facing representation. Each type in
[to_string_conversions.rs](../../src/types/to_string_conversions.rs) implements
`Display` with `fmt` and `write!`. Rust provides `ToString` automatically for
types implementing `Display`, so calling `.to_string()` uses that
representation.

For example, the circle implementation is:

```rust
impl std::fmt::Display for Circle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Circle with radius: {}", self.radius)
    }
}
```

The conversion helpers call `.to_string()` and return the resulting text. The
print helpers call `.to_string()` and pass it to `println!`, which adds a
newline. Tests pass references such as `&circle`, so the helper borrows the
value rather than taking ownership.

## Test-by-test breakdown

### `test_circle_to_string`

1. Construct `Circle { radius: 5.0 }`.
2. Call `circle_to_string(&circle)`.
3. Use `assert_eq!` to compare the returned value with
   `"Circle with radius: 5"`.

This checks the label, spacing, and formatted radius. With default `Display`
formatting, this floating-point value appears as `5`, not `5.0`.

### `test_print_circle`

Construct a circle with radius `5.0` and call `print_circle(&circle)`. The test
passes if the call completes without panicking. With `--nocapture`, the
observed output is:

```text
Circle with radius: 5
```

The test does **not** capture or assert stdout.

### `test_rectangle_to_string`

Construct a rectangle with width `4.0` and height `6.0`, then call
`rectangle_to_string(&rectangle)`. The assertion compares the result exactly
with:

```text
Rectangle with width: 4 and height: 6
```

This checks both dimensions, their order, and the connecting text.

### `test_print_rectangle`

Construct the same rectangle and call `print_rectangle(&rectangle)`. The call
is a smoke test: it checks for a panic, but does not assert stdout. With
`--nocapture`, its output is:

```text
Rectangle with width: 4 and height: 6
```

### `test_person_to_string`

Construct a `Person` with Alice's name, age, contact details, location,
occupation, employer, employment status, height, and weight. Then call
`person_to_string(&person)` and compare the complete result with:

```text
Person with name: Alice, age: 30, email: alice@example.com, phone: 555-0100, address: 123 Main St, city: Springfield, country: USA, occupation: Engineer, company: Example Corp, employed: true, height: 170 cm, weight: 65 kg
```

The exact comparison checks every field, the field order, punctuation,
spacing, boolean value, and measurement units. The `170.0` and `65.0` values
are displayed as `170` and `65` by default.

### `test_print_person`

Construct the same `Person` and call `print_person(&person)`. This checks that
the print function completes without panicking; it does not assert the
printed text. With `--nocapture`, the output is the same person representation
shown above, followed by a newline.

### `test_student_to_string`

Construct `Student { name: "Bob".to_string(), age: 20 }` and call
`student_to_string(&student)`. The test asserts the exact result:

```text
Student with name: Bob and age: 20
```

This checks the name, age, and wording of the student representation.

### `test_print_student`

Construct the same student and call `print_student(&student)`. The test checks
that printing does not panic, without capturing or asserting stdout. With
`--nocapture`, the output is:

```text
Student with name: Bob and age: 20
```

## How to run the tests

From the `backend/rust/fundamentals` directory, run:

```powershell
cargo test --manifest-path 01-basics\Cargo.toml --test to_string_conversions_test -- --nocapture
```

`--test to_string_conversions_test` selects this integration-test target;
`--nocapture` shows printed output, which Rust normally captures for passing
tests. Tests can run concurrently, so the order of output lines and test
results may vary.

The command above was run successfully: **8 passed, 0 failed**.

## Rust concepts demonstrated

| Concept | Where |
|---|---|
| `Display` and `write!` | Each type's `fmt` implementation |
| `ToString` from `Display` | The conversion and print helpers' `.to_string()` calls |
| Borrowing | The `&circle`, `&rectangle`, `&person`, and `&student` arguments |
| Exact string assertions | The four `*_to_string` tests |
| Printing | The four `print_*` tests and `println!` |

## What these tests don't cover

- The print tests do not assert stdout or its trailing newline.
- `Square`, `square_to_string`, and `print_square` are implemented but not
  tested in this test file.
- Other inputs, including fractional or negative dimensions, different
  personal details, and `is_employed: false`, are not exercised.
- The tests use the conversion helpers rather than asserting direct
  `format!` or `.to_string()` calls on the types.
