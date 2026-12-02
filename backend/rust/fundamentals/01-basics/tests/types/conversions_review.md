# Conversions — Review

## What is conversion in Rust?

Conversion transforms a value from one type into another. Rust offers several mechanisms:

| Mechanism | Syntax | Checked? | Use case |
|-----------|--------|----------|----------|
| `as` cast | `value as TargetType` | No — silent truncation | Primitive → primitive |
| `From` trait | `TargetType::from(value)` | Depends on impl | Idiomatic, infallible conversion |
| `Into` trait | `value.into()` | Depends on impl | Auto-implemented when `From` exists |
| `TryFrom` trait | `TargetType::try_from(value)` | Yes — returns `Result` | Fallible conversion |
| `TryInto` trait | `value.try_into()` | Yes — returns `Result` | Auto-implemented when `TryFrom` exists |
| Parsing | `"42".parse::<T>()` | Yes — returns `Result` | String → typed value |

### The `From` trait

```rust
impl From<Source> for Target {
    fn from(value: Source) -> Self {
        // conversion logic
    }
}
```

Implementing `From<Source> for Target` **automatically** gives you `Into<Target> for Source` for free. This is the idiomatic way to define infallible conversions in Rust.

### `Option` and `Result` as conversion inputs

`Option<T>` represents a value that may or may not exist. `Result<T, E>` represents a value that may have failed to compute. Both are common conversion sources — you need a default when the value is absent or errored.

---

## Module structure

```
src/types/
  mod.rs            → `mod conversions; pub use conversions::*;`
  conversions.rs    → Number struct, From<i32>, and 12 conversion functions
```

The `mod.rs` re-exports everything via `pub use conversions::*;`, so the public API is `basics::types::function_name`.

---

## The `Number` struct

```rust
pub struct Number {
    pub value: i32,
}
```

A simple wrapper around `i32`. The `pub` field lets integration tests construct and inspect `Number` directly.

### `From<i32>` implementation

```rust
impl From<i32> for Number {
    fn from(value: i32) -> Self {
        Number { value }
    }
}
```

This is the **canonical** conversion — every other function ultimately delegates to this. Note: `impl` blocks **cannot** have visibility qualifiers (`pub impl` is a compile error). The visibility is inherited from the trait.

---

## Function-by-function breakdown

### get_number_from_i32

```rust
pub fn get_number_from_i32(value: i32) -> Number {
    Number::from(value)
}
```

Direct wrapper around `From<i32>`. Demonstrates the idiomatic conversion path.

### get_number_from_string

```rust
pub fn get_number_from_string(value: &str) -> Number {
    let parsed_value = value.parse::<i32>().unwrap_or(0);
    Number::from(parsed_value)
}
```

Parses a string into `i32`. Uses `unwrap_or(0)` as the fallback for invalid input — `"hello"` becomes `0`, not an error. This is a **design choice**: silent defaulting vs. propagating failure.

### get_number_from_option

```rust
pub fn get_number_from_option(value: Option<i32>) -> Number {
    let parsed_value = value.unwrap_or(0);
    Number::from(parsed_value)
}
```

Converts `Option<i32>` to `Number`. `Some(42)` → `42`, `None` → `0`.

### get_number_from_result

```rust
pub fn get_number_from_result(value: Result<i32, &str>) -> Number {
    let parsed_value = value.unwrap_or(0);
    Number::from(parsed_value)
}
```

Converts `Result<i32, &str>` to `Number`. `Ok(42)` → `42`, `Err("oops")` → `0`. The error type `&str` is discarded — no logging, no propagation.

### get_number_from_bool

```rust
pub fn get_number_from_bool(value: bool) -> Number {
    let parsed_value = if value { 1 } else { 0 };
    Number::from(parsed_value)
}
```

Boolean to integer. `true` → `1`, `false` → `0`. Common in C-style APIs and bit manipulation.

### get_number_from_f64

```rust
pub fn get_number_from_f64(value: f64) -> Number {
    let parsed_value = value as i32;
    Number::from(parsed_value)
}
```

Float to integer via `as` — **truncates** toward zero. `42.9` → `42`, `-3.7` → `-3`.

### get_number_from_char

```rust
pub fn get_number_from_char(value: char) -> Number {
    let parsed_value = value as i32;
    Number::from(parsed_value)
}
```

Character to its Unicode code point. `'A'` → `65`, `'a'` → `97`, `'ñ'` → `241`.

### get_number_from_u32 / get_number_from_i64 / get_number_from_u64 / get_number_from_isize / get_number_from_usize / get_number_from_f32

All follow the same pattern: `value as i32` then `Number::from(...)`. These are narrowing casts for types larger than `i32` — values outside `i32`'s range will silently truncate.

---

## Test-by-test breakdown

### test_get_number_from_i32

```rust
let num = get_number_from_i32(42);
assert_eq!(num.value, 42);
```

Direct `i32 → Number` conversion via `From<i32>`.

### test_get_number_from_u32

```rust
let num = get_number_from_u32(42);
assert_eq!(num.value, 42);
```

`u32 → i32` widening (safe for small values).

### test_get_number_from_i64

```rust
let num = get_number_from_i64(42);
assert_eq!(num.value, 42);
```

`i64 → i32` narrowing with a value that fits.

### test_get_number_from_u64

```rust
let num = get_number_from_u64(42);
assert_eq!(num.value, 42);
```

`u64 → i32` narrowing.

### test_get_number_from_isize

```rust
let num = get_number_from_isize(42);
assert_eq!(num.value, 42);
```

`isize → i32` (platform-dependent source size).

### test_get_number_from_usize

```rust
let num = get_number_from_usize(42);
assert_eq!(num.value, 42);
```

`usize → i32` (platform-dependent source size).

### test_get_number_from_f32

```rust
let num = get_number_from_f32(42.0);
assert_eq!(num.value, 42);
```

`f32 → i32` truncation with an exact value.

### test_get_number_from_f64

```rust
let num = get_number_from_f64(42.0);
assert_eq!(num.value, 42);
```

`f64 → i32` truncation.

### test_get_number_from_char

```rust
let num = get_number_from_char('A');
assert_eq!(num.value, 65);
```

`char → i32` Unicode code point. `'A'` is U+0041 = 65.

### test_get_number_from_bool

```rust
let num = get_number_from_bool(true);
assert_eq!(num.value, 1);
let num = get_number_from_bool(false);
assert_eq!(num.value, 0);
```

Tests **both** boolean values in one test. Good coverage — confirms `true → 1` and `false → 0`.

### test_get_number_from_string

```rust
let num = get_number_from_string("42");
assert_eq!(num.value, 42);
```

String parsing. Only tests the happy path — doesn't test `"hello"` → `0` fallback.

### test_get_number_from_option

```rust
let num = get_number_from_option(Some(42));
assert_eq!(num.value, 42);
let num = get_number_from_option(None);
assert_eq!(num.value, 0);
```

Tests **both** branches: `Some` and `None`. Good coverage.

### test_get_number_from_result

```rust
let num = get_number_from_result(Ok(42));
assert_eq!(num.value, 42);
let num = get_number_from_result(Err("error"));
assert_eq!(num.value, 0);
```

Tests **both** branches: `Ok` and `Err`. Good coverage.

### test_get_number_from_from_i32

```rust
let num = get_number_from_i32(42);
assert_eq!(num.value, 42);
```

**Duplicate** of `test_get_number_from_i32`. Same function, same input, same assertion.

---

## Rust concepts demonstrated

| Concept | Where |
|---------|-------|
| `From` trait implementation | `impl From<i32> for Number` |
| `From` auto-implements `Into` | Implicit — callers can use `.into()` |
| Trait impl visibility inheritance | `impl` cannot have `pub` |
| String parsing with `parse::<T>()` | `get_number_from_string` |
| `Option::unwrap_or` defaulting | `get_number_from_option` |
| `Result::unwrap_or` defaulting | `get_number_from_result` |
| Boolean to integer conversion | `get_number_from_bool` |
| `as` casting (primitive) | `get_number_from_f64`, `get_number_from_char`, etc. |
| Struct field access `.value` | All tests |
| Integration test import pattern | `use basics::types::*;` |

---

## What these tests don't cover

- **Truncation edge cases**: `42.9 as i32` → `42` (fractional loss)
- **Overflow edge cases**: `300u32 as i32` on systems where it matters, or `i64::MAX as i32`
- **Invalid string parsing**: `"hello"` → `0` (the fallback path)
- **Negative char code points**: chars above `i32::MAX` (unlikely but possible in theory)
- **Large unsigned values**: `u64::MAX as i32` wraps to `-1`

---

## 14 tests — all passing

Tests cover: primitive conversions (integers, floats, char, bool), string parsing, Option/Result handling with both branches tested, and the `From` trait pattern. One test (`test_get_number_from_from_i32`) is a duplicate of `test_get_number_from_i32`.
