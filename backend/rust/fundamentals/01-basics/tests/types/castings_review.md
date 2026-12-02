# Castings — Review

## What is casting in Rust?

Casting converts a value from one type to another. Rust uses the **`as`** keyword for primitive casts:

```rust
let x: i32 = 42;
let y: f64 = x as f64;  // i32 → f64
```

### Key rules

| Rule | Explanation |
|------|-------------|
| `as` is for **primitive types only** | Integers, floats, booleans, pointers — not structs or enums |
| `as` is **unchecked** | No panic on overflow; bits are truncated or reinterpreted |
| Widening (small → big) | Always safe: `u8 → i32`, `f32 → f64` |
| Narrowing (big → small) | **Dangerous**: `i64 → i32` truncates high bits, `f64 → f32` loses precision |
| Float → integer | **Truncates** toward zero: `42.9 as i32` → `42` (the `.9` is lost silently) |
| Negative → unsigned | Reinterpreted as two's complement: `-1i32 as u32` → `4294967295` |

### When to use `as` vs `TryFrom`/`TryInto`

- `as` — you **know** the value fits, or you accept silent truncation
- `TryFrom`/`TryInto` — you need a **checked** cast that returns `Result<T, Error>`

```rust
// Unchecked — may silently truncate
let big: i64 = 300;
let small: u8 = big as u8;  // 44 (300 % 256)

// Checked — returns Err on overflow
let result: Result<u8, _> = big.try_into();  // Err
```

---

## Module structure

```
src/types/
  mod.rs         → re-exports: `mod castings; pub use castings::*;`
  castings.rs    → all casting functions
```

The `mod.rs` uses `pub use castings::*;` so the public API is `basics::types::function_name`, not `basics::types::castings::function_name`.

---

## Function-by-function breakdown

### get_casted_value

```rust
pub fn get_casted_value() -> i32 {
    let value: f64 = 42.0;
    value as i32
}
```

`f64 → i32`. Float-to-integer cast. The value `42.0` converts exactly to `42`. If the float had a fractional part (e.g. `42.9`), it would be **truncated** toward zero — not rounded.

### get_casted_value_from_int

```rust
pub fn get_casted_value_from_int() -> f64 {
    let value: i32 = 42;
    value as f64
}
```

`i32 → f64`. Widening cast. `f64` can represent every `i32` value exactly, so no precision is lost.

### get_casted_value_from_u8

```rust
pub fn get_casted_value_from_u8() -> i32 {
    let value: u8 = 42;
    value as i32
}
```

`u8 → i32`. Widening unsigned to signed. Safe because `i32`'s range fully contains `u8`'s range (0–255).

### get_casted_value_from_i16

```rust
pub fn get_casted_value_from_i16() -> i32 {
    let value: i16 = 42;
    value as i32
}
```

`i16 → i32`. Widening signed to signed. Safe — `i32` contains all `i16` values.

### get_casted_value_from_i32

```rust
pub fn get_casted_value_from_i32() -> i64 {
    let value: i32 = 42;
    value as i64
}
```

`i32 → i64`. Widening 32-bit to 64-bit. Safe — no data loss possible.

### get_casted_value_from_i64

```rust
pub fn get_casted_value_from_i64() -> i32 {
    let value: i64 = 42;
    value as i32
}
```

`i64 → i32`. **Narrowing** — potentially dangerous. With `42` it's safe, but values outside `i32`'s range (`-2,147,483,648` to `2,147,483,647`) would silently truncate.

### get_casted_value_from_u32

```rust
pub fn get_casted_value_from_u32() -> i64 {
    let value: u32 = 42;
    value as i64
}
```

`u32 → i64`. Unsigned to wider signed. Safe — `i64`'s positive range covers all `u32` values.

### get_casted_value_from_u64

```rust
pub fn get_casted_value_from_u64() -> i64 {
    let value: u64 = 42;
    value as i64
}
```

`u64 → i64`. **Same size, different signedness**. Safe for small values, but `u64` values above `i64::MAX` (`9,223,372,036,854,775,807`) will produce negative results due to two's complement reinterpretation.

### get_casted_value_from_f32

```rust
pub fn get_casted_value_from_f32() -> f64 {
    let value: f32 = 42.0;
    value as f64
}
```

`f32 → f64`. Widening single to double precision. No precision loss — `f64` has 53 bits of mantissa vs `f32`'s 24.

### get_casted_value_from_f64

```rust
pub fn get_casted_value_from_f64() -> f32 {
    let value: f64 = 42.0;
    value as f32
}
```

`f64 → f32`. **Narrowing** — potentially loses precision. `42.0` is fine, but `f64` can represent values that `f32` cannot. Values larger than `f32::MAX` become `inf`.

### get_casted_value_from_u8_to_f64

```rust
pub fn get_casted_value_from_u8_to_f64() -> f64 {
    let value: u8 = 42;
    value as f64
}
```

`u8 → f64`. Integer to double precision. Safe — every `u8` value is exactly representable in `f64`.

### get_casted_value_from_u16_to_f64

```rust
pub fn get_casted_value_from_u16_to_f64() -> f64 {
    let value: u16 = 42;
    value as f64
}
```

`u16 → f64`. Safe — `f64`'s 53-bit mantissa covers all `u16` values (0–65,535) exactly.

### get_casted_value_from_u32_to_f64

```rust
pub fn get_casted_value_from_u32_to_f64() -> f64 {
    let value: u32 = 42;
    value as f64
}
```

`u32 → f64`. Safe — `f64` can represent every `u32` value exactly (32 bits < 53-bit mantissa).

### get_casted_value_from_u64_to_f64

```rust
pub fn get_casted_value_from_u64_to_f64() -> f64 {
    let value: u64 = 42;
    value as f64
}
```

`u64 → f64`. **Potentially lossy**. `f64` has only 53 bits of mantissa, but `u64` can hold 64-bit values. Large `u64` values (above `2^53`) will lose precision.

---

## Test-by-test breakdown

### test_get_casted_value

```rust
assert_eq!(get_casted_value(), 42);
```

Verifies `f64 → i32` cast of `42.0` produces `42`.

### test_get_casted_value_from_int

```rust
assert_eq!(get_casted_value_from_int(), 42.0);
```

Verifies `i32 → f64` cast of `42` produces `42.0`.

### test_get_casted_value_from_u8

```rust
assert_eq!(get_casted_value_from_u8(), 42);
```

Verifies `u8 → i32` widening.

### test_get_casted_value_from_i16

```rust
assert_eq!(get_casted_value_from_i16(), 42);
```

Verifies `i16 → i32` widening.

### test_get_casted_value_from_i32

```rust
assert_eq!(get_casted_value_from_i32(), 42);
```

Verifies `i32 → i64` widening.

### test_get_casted_value_from_i64

```rust
assert_eq!(get_casted_value_from_i64(), 42);
```

Verifies `i64 → i32` narrowing with a value that fits.

### test_get_casted_value_from_u32

```rust
assert_eq!(get_casted_value_from_u32(), 42);
```

Verifies `u32 → i64` cast.

### test_get_casted_value_from_u64

```rust
assert_eq!(get_casted_value_from_u64(), 42);
```

Verifies `u64 → i64` reinterpretation with a small value.

### test_get_casted_value_from_f32

```rust
assert_eq!(get_casted_value_from_f32(), 42.0);
```

Verifies `f32 → f64` widening.

### test_get_casted_value_from_f64

```rust
assert_eq!(get_casted_value_from_f64(), 42.0);
```

Verifies `f64 → f32` narrowing with an exactly-representable value.

### test_get_casted_value_from_u8_to_f64

```rust
assert_eq!(get_casted_value_from_u8_to_f64(), 42.0);
```

Verifies `u8 → f64` cast.

### test_get_casted_value_from_u16_to_f64

```rust
assert_eq!(get_casted_value_from_u16_to_f64(), 42.0);
```

Verifies `u16 → f64` cast.

### test_get_casted_value_from_u32_to_f64

```rust
assert_eq!(get_casted_value_from_u32_to_f64(), 42.0);
```

Verifies `u32 → f64` cast.

### test_get_casted_value_from_u64_to_f64

```rust
assert_eq!(get_casted_value_from_u64_to_f64(), 42.0);
```

Verifies `u64 → f64` cast.

---

## Rust concepts demonstrated

| Concept | Where |
|---------|-------|
| `as` keyword for primitive casting | All functions |
| Widening casts (safe) | `u8 → i32`, `i32 → i64`, `f32 → f64`, etc. |
| Narrowing casts (unsafe, silent truncation) | `i64 → i32`, `f64 → f32` |
| Float → integer truncation | `get_casted_value()` — `f64 → i32` |
| Signedness reinterpretation | `u64 → i64` |
| Integer → float (may lose precision for large values) | `u64 → f64` |
| Type suffixes on literals | Source: `42.0` (f64), `42` (inferred i32) |
| Module re-export pattern | `mod.rs`: `mod castings; pub use castings::*;` |
| Integration test import | `use basics::types::*;` |

---

## What these tests don't cover

These tests verify that `as` casting **compiles and runs** for the value `42` across many type pairs. They do **not** test edge cases where casting behaves dangerously:

- **Truncation**: `42.9 as i32` → `42` (fractional part lost silently)
- **Overflow/narrowing**: `300i32 as u8` → `44` (wraps, no panic in release builds)
- **Precision loss**: `1_000_000_000_000f64 as f32` (significant digits lost)
- **Negative → unsigned**: `-1i32 as u32` → `4294967295` (two's complement)
- **Checked alternatives**: `TryFrom`/`TryInto` for safe conversions

---

## 14 tests — all passing

All tests verify pure casting functions with concrete expected values. No side effects, no I/O. Each test confirms one cast direction works correctly for the value `42`.
