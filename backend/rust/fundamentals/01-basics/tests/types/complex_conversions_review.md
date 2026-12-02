# Complex Conversions — Review

## What is a complex number?

A complex number has two components: a **real** part and an **imaginary** part, written as `a + bi` where `i² = -1`.

```rust
pub struct ComplexConversion {
    pub real: f64,
    pub imag: f64,
}
```

Both parts are stored as `f64` (double-precision floats), which gives ~15 significant decimal digits of precision.

### Why f64 for both parts?

- Floating-point can represent integers, fractions, and very large/small values
- `f64` avoids the precision loss of `f32` for accumulated calculations
- The imaginary part is `f64` even when it's `0.0` — this is intentional for type uniformity

---

## Module structure

```
src/types/
  mod.rs                  → `mod complex_conversion; pub use complex_conversion::*;`
  complex_conversion.rs   → ComplexConversion struct, two From impls, and 13 conversion functions
```

The `mod.rs` re-exports everything via `pub use complex_conversion::*;`, so the public API is `basics::types::function_name`.

---

## From trait implementations

### `From<f64>`

```rust
impl From<f64> for ComplexConversion {
    fn from(value: f64) -> Self {
        ComplexConversion {
            real: value,
            imag: 0.0,
        }
    }
}
```

The primary conversion — `f64` maps directly to the real part. This is the most natural input type for complex numbers.

### `From<i32>`

```rust
impl From<i32> for ComplexConversion {
    fn from(value: i32) -> Self {
        ComplexConversion {
            real: value as f64,
            imag: 0.0,
        }
    }
}
```

Integer to complex — casts to `f64` first, then sets imaginary to zero.

---

## Function-by-function breakdown

### get_complex_from_f64

```rust
pub fn get_complex_from_f64(value: f64) -> ComplexConversion {
    ComplexConversion::from(value)
}
```

Delegates to `From<f64>`. The idiomatic path.

### get_complex_from_i32

```rust
pub fn get_complex_from_i32(value: i32) -> ComplexConversion {
    ComplexConversion::from(value)
}
```

Delegates to `From<i32>`. The idiomatic path.

### get_complex_from_u32 / get_complex_from_i64 / get_complex_from_u64 / get_complex_from_isize / get_complex_from_usize / get_complex_from_f32

These six functions bypass the `From` trait and construct `ComplexConversion` directly:

```rust
ComplexConversion {
    real: value as f64,
    imag: 0.0,
}
```

All narrow or widen to `f64`, then set imaginary to zero. This is a **missed opportunity** — implementing `From<T> for ComplexConversion` for each type would give a consistent API and auto-implement `Into`.

### get_complex_from_char

```rust
pub fn get_complex_from_char(value: char) -> ComplexConversion {
    ComplexConversion {
        real: value as u32 as f64,
        imag: 0.0,
    }
}
```

Character → Unicode code point → `f64`. The double cast (`char → u32 → f64`) is necessary because `char` cannot be cast directly to `f64`.

### get_complex_from_bool

```rust
pub fn get_complex_from_bool(value: bool) -> ComplexConversion {
    ComplexConversion {
        real: if value { 1.0 } else { 0.0 },
        imag: 0.0,
    }
}
```

Boolean to numeric: `true → 1.0`, `false → 0.0`.

### get_complex_from_string

```rust
pub fn get_complex_from_string(value: &str) -> ComplexConversion {
    let parsed_value = value.parse::<f64>().unwrap_or(0.0);
    ComplexConversion {
        real: parsed_value,
        imag: 0.0,
    }
}
```

String → `f64` via `parse`, with `0.0` fallback for invalid input. `"hello"` → `0.0 + 0i`.

### get_complex_from_option

```rust
pub fn get_complex_from_option(value: Option<f64>) -> ComplexConversion {
    let parsed_value = value.unwrap_or(0.0);
    ComplexConversion {
        real: parsed_value,
        imag: 0.0,
    }
}
```

`Some(3.5) → 3.5 + 0i`, `None → 0.0 + 0i`.

### get_complex_from_result

```rust
pub fn get_complex_from_result(value: Result<f64, impl std::fmt::Debug>) -> ComplexConversion {
    let parsed_value = value.unwrap_or(0.0);
    ComplexConversion {
        real: parsed_value,
        imag: 0.0,
    }
}
```

`Ok(3.5) → 3.5 + 0i`, `Err(e) → 0.0 + 0i`. The error type uses `impl Trait` syntax (bounded by `Debug`) for flexibility — any debuggable error type works.

### get_complex_from_tuple

```rust
pub fn get_complex_from_tuple(value: (f64, f64)) -> ComplexConversion {
    ComplexConversion {
        real: value.0,
        imag: value.1,
    }
}
```

**The only function that sets a non-zero imaginary part.** Takes `(real, imag)` as a tuple and maps directly to the struct fields.

---

## Test-by-test breakdown

### test_get_complex_from_f64

```rust
let complex = get_complex_from_f64(3.5);
assert_eq!(complex.real, 3.5);
assert_eq!(complex.imag, 0.0);
```

Verifies `f64 → ComplexConversion` sets real part correctly, imaginary is zero.

### test_get_complex_from_i32

```rust
let complex = get_complex_from_i32(3);
assert_eq!(complex.real, 3.0);
assert_eq!(complex.imag, 0.0);
```

`i32 → f64 → ComplexConversion`. Note the assertion uses `3.0` (f64), not `3` (i32).

### test_get_complex_from_u32

```rust
let complex = get_complex_from_u32(3);
assert_eq!(complex.real, 3.0);
assert_eq!(complex.imag, 0.0);
```

Unsigned 32-bit to complex.

### test_get_complex_from_i64

```rust
let complex = get_complex_from_i64(3);
assert_eq!(complex.real, 3.0);
assert_eq!(complex.imag, 0.0);
```

64-bit signed to complex (narrowing to f64, but `3` is safe).

### test_get_complex_from_u64

```rust
let complex = get_complex_from_u64(3);
assert_eq!(complex.real, 3.0);
assert_eq!(complex.imag, 0.0);
```

64-bit unsigned to complex.

### test_get_complex_from_isize

```rust
let complex = get_complex_from_isize(3);
assert_eq!(complex.real, 3.0);
assert_eq!(complex.imag, 0.0);
```

Platform-dependent signed integer to complex.

### test_get_complex_from_usize

```rust
let complex = get_complex_from_usize(3);
assert_eq!(complex.real, 3.0);
assert_eq!(complex.imag, 0.0);
```

Platform-dependent unsigned integer to complex.

### test_get_complex_from_f32

```rust
let complex = get_complex_from_f32(3.5);
assert_eq!(complex.real, 3.5);
assert_eq!(complex.imag, 0.0);
```

Single-precision to double-precision widening.

### test_get_complex_from_char

```rust
let complex = get_complex_from_char('A');
assert_eq!(complex.real, 65.0);
assert_eq!(complex.imag, 0.0);
```

`'A'` → Unicode U+0041 → `65.0`. Double-cast chain: `char → u32 → f64`.

### test_get_complex_from_bool

```rust
let complex = get_complex_from_bool(true);
assert_eq!(complex.real, 1.0);
assert_eq!(complex.imag, 0.0);
```

Only tests `true`. Missing test for `false → 0.0`.

### test_get_complex_from_string

```rust
let complex = get_complex_from_string("3.5");
assert_eq!(complex.real, 3.5);
assert_eq!(complex.imag, 0.0);
```

String parsing. Only tests valid input — missing `"hello" → 0.0` fallback test.

### test_get_complex_from_option

```rust
let complex = get_complex_from_option(Some(3.5));
assert_eq!(complex.real, 3.5);
assert_eq!(complex.imag, 0.0);
```

Only tests `Some`. Missing `None → 0.0` fallback test.

### test_get_complex_from_result

```rust
let complex = get_complex_from_result(Ok::<f64, &str>(3.5));
assert_eq!(complex.real, 3.5);
assert_eq!(complex.imag, 0.0);
```

Only tests `Ok`. Missing `Err → 0.0` fallback test. The type annotation `Ok::<f64, &str>` is required — without it, the compiler can't infer the error type.

### test_get_complex_from_tuple

```rust
let complex = get_complex_from_tuple((3.5, 4.5));
assert_eq!(complex.real, 3.5);
assert_eq!(complex.imag, 4.5);
```

**The only test that verifies a non-zero imaginary part.** Confirms both struct fields are set correctly from tuple positions.

---

## Rust concepts demonstrated

| Concept | Where |
|---------|-------|
| `From` trait (multiple implementations) | `From<f64>`, `From<i32>` for `ComplexConversion` |
| Direct struct construction | Most functions — bypass `From` for some types |
| `impl Trait` in parameter position | `get_complex_from_result(... Result<f64, impl Debug>)` |
| String parsing with `parse::<T>()` | `get_complex_from_string` |
| `Option::unwrap_or` defaulting | `get_complex_from_option` |
| `Result::unwrap_or` defaulting | `get_complex_from_result` |
| Double cast chain | `char → u32 → f64` in `get_complex_from_char` |
| Boolean conditional expression | `if value { 1.0 } else { 0.0 }` |
| Tuple indexing `.0`, `.1` | `get_complex_from_tuple` |
| Float literal type inference | `0.0` defaults to `f64`, `3.5` defaults to `f64` |
| Type annotation for `Ok` | `Ok::<f64, &str>(3.5)` in test |

---

## What these tests don't cover

- **Non-zero imaginary for most functions**: Every function except `get_complex_from_tuple` always sets `imag = 0.0`. Tests confirm this pattern but don't test anything more interesting.
- **Fallback paths**: `None → 0.0`, `Err → 0.0`, `"invalid" → 0.0` are not tested in the complex conversions suite.
- **Negative values**: No test with `-3.5` or negative integers.
- **Precision loss**: `f32::MAX as f64` or very large `i64`/`u64` values that lose precision when cast to `f64`.
- **Boolean false**: `get_complex_from_bool(false)` is never tested.

---

## 14 tests — all passing

Tests cover: primitive-to-complex conversions (integers, floats, char, bool), string parsing, Option/Result handling, and tuple-to-complex (the only test with a non-zero imaginary part). The fallback/error branches of `Option`, `Result`, and string parsing are **not** tested.
