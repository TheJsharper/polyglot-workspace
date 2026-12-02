# TryFrom Conversions - Review

## What is the `TryFrom` trait?

`TryFrom` represents a conversion that can fail. Unlike `From`, its `try_from`
method returns a `Result`.

```rust
trait TryFrom<T>: Sized {
    type Error;

    fn try_from(value: T) -> Result<Self, Self::Error>;
}
```

In this example, an integer converts to `EvenNumber` only when it is even:

- `2` produces `Ok(EvenNumber(2))`.
- `3` produces `Err(())`.

`TryInto` is the opposite view of the same conversion:

```rust
let number: Result<EvenNumber, ()> = 2_i32.try_into();
let number = EvenNumber::try_from(2_i32);
```

As with `From` and `Into`, implementing `TryFrom<T> for U` supplies the
corresponding `TryInto<U> for T` implementation.

## Module structure

```text
src/types/
  mod.rs                    -> declares and re-exports try_from_conversions
  try_from_conversions.rs   -> EvenNumber, TryFrom implementations, helpers

tests/types/
  try_from_conversions_test.rs       -> integration tests
  try_from_conversions_review.md     -> this review
```

The source submodule is private, but [mod.rs](../../src/types/mod.rs) re-exports
its public items:

```rust
mod try_from_conversions;
pub use try_from_conversions::*;
```

The test therefore imports the public API through `basics::types`:

```rust
use basics::types::*;
```

## The `EvenNumber` type

```rust
pub struct EvenNumber(pub i32);
```

`EvenNumber` is a tuple struct wrapping one `i32`. Its field is public because
of the `pub i32` field declaration.

The type models a value that is accepted only when it is even, but the tests do
not verify the value stored inside it. They verify only whether the conversion
returns `Ok` or `Err`.

## The `TryFrom` implementations

### `TryFrom<i32> for EvenNumber`

```rust
impl TryFrom<i32> for EvenNumber {
    type Error = ();

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        if value % 2 == 0 {
            Ok(EvenNumber(value))
        } else {
            Err(())
        }
    }
}
```

The remainder operation `% 2` determines parity:

- remainder `0`: the input is even and conversion succeeds;
- remainder `1` or `-1`: the input is odd and conversion fails.

The error type is the unit type `()`, so it communicates failure but contains no
reason.

### `TryFrom<u32> for EvenNumber`

```rust
impl TryFrom<u32> for EvenNumber {
    type Error = ();

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        if value % 2 == 0 {
            Ok(EvenNumber(value as i32))
        } else {
            Err(())
        }
    }
}
```

This follows the same parity test, then converts the `u32` to the struct's
stored `i32` with `as`. Values above `i32::MAX` wrap to another bit pattern
rather than being rejected.

### `TryFrom<i64> for EvenNumber`

```rust
impl TryFrom<i64> for EvenNumber {
    type Error = ();

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        if value % 2 == 0 {
            Ok(EvenNumber(value as i32))
        } else {
            Err(())
        }
    }
}
```

This also checks the original input before narrowing it to `i32`. Values
outside the `i32` range are silently reduced to their low 32 bits.

For the even/odd decision, integer casts to a smaller fixed-width type preserve
the least-significant bit, so they do not change parity. However, the numeric
value stored in `EvenNumber` may no longer equal the original input.

## Helper functions

### `try_into_even_number`

```rust
pub fn try_into_even_number(value: i32) -> Result<EvenNumber, ()> {
    EvenNumber::try_from(value)
}
```

This is the direct wrapper for the `TryFrom<i32>` implementation. Despite its
name, it calls `TryFrom` rather than the `.try_into()` method.

### Directly supported input types

```rust
try_into_even_number_from_u32(2);
try_into_even_number_from_i64(2);
```

These helpers delegate to the matching explicit `TryFrom` implementations:

- `u32` uses `TryFrom<u32>`.
- `i64` uses `TryFrom<i64>`.

### Narrowed input types

The remaining helpers first cast the input to a supported type:

```rust
try_into_even_number_from_usize  -> value as u32 -> TryFrom<u32>
try_into_even_number_from_isize  -> value as i32 -> TryFrom<i32>
try_into_even_number_from_u64    -> value as i32 -> TryFrom<i32>
try_into_even_number_from_i128   -> value as i32 -> TryFrom<i32>
try_into_even_number_from_u128   -> value as i32 -> TryFrom<i32>
try_into_even_number_from_i16    -> value as i32 -> TryFrom<i32>
try_into_even_number_from_u16    -> value as i32 -> TryFrom<i32>
try_into_even_number_from_i8     -> value as i32 -> TryFrom<i32>
try_into_even_number_from_u8     -> value as i32 -> TryFrom<i32>
```

The signed 8-bit, signed 16-bit, unsigned 8-bit, and unsigned 16-bit values all
fit in `i32`, so those casts cannot lose numeric range.

`isize`, `usize`, `u64`, `i128`, and `u128` can exceed the range of the
intermediate type. Their conversion currently uses `as`, which truncates rather
than reports an overflow error. Because this module's stated validation is
parity, the success/failure result remains correct, but the wrapped value can be
changed.

## Test-by-test explanation

Every test uses the same two branches:

```rust
assert!(conversion(2).is_ok());
assert!(conversion(3).is_err());
```

The first branch verifies acceptance of a representative even value. The
second verifies rejection of a representative odd value.

### `test_try_into_even_number`

Tests the `i32` wrapper:

- `try_into_even_number(2)` calls `TryFrom<i32>` and succeeds.
- `try_into_even_number(3)` calls `TryFrom<i32>` and fails.

This directly tests the core parity rule.

### `test_try_into_even_number_from_u32`

Tests the explicit `TryFrom<u32>` implementation:

- `2_u32` is accepted.
- `3_u32` is rejected.

It covers the unsigned 32-bit path but not values that do not fit in `i32`.

### `test_try_into_even_number_from_i64`

Tests the explicit `TryFrom<i64>` implementation:

- `2_i64` is accepted.
- `3_i64` is rejected.

It covers dispatch to the `i64` implementation but not narrowing of a value
outside the `i32` range.

### `test_try_into_even_number_from_usize`

Tests the platform-sized unsigned helper:

- `usize::try_into...` converts `2` to `u32`, then uses `TryFrom<u32>`.
- `3` follows the same path and is rejected.

`usize` is 32 bits on a 32-bit platform and 64 bits on a 64-bit platform.
The helper has the same result on either for the small tested values.

### `test_try_into_even_number_from_isize`

Tests the platform-sized signed helper:

- `2` is cast to `i32` and accepted.
- `3` is cast to `i32` and rejected.

It demonstrates the signed platform-sized path with range-safe values.

### `test_try_into_even_number_from_u64`

Tests the unsigned 64-bit helper:

- `2_u64` becomes `2_i32` and succeeds.
- `3_u64` becomes `3_i32` and fails.

The test does not exercise overflow from `u64` to `i32`.

### `test_try_into_even_number_from_i128`

Tests the signed 128-bit helper:

- `2_i128` becomes `2_i32` and succeeds.
- `3_i128` becomes `3_i32` and fails.

Negative values and values wider than `i32` are not tested.

### `test_try_into_even_number_from_u128`

Tests the unsigned 128-bit helper:

- `2_u128` becomes `2_i32` and succeeds.
- `3_u128` becomes `3_i32` and fails.

Large unsigned values are not covered.

### `test_try_into_even_number_from_i16`

Tests `i16`:

- `2_i16` widens to `i32` safely and succeeds.
- `3_i16` widens to `i32` safely and fails.

### `test_try_into_even_number_from_u16`

Tests `u16`:

- `2_u16` widens to `i32` safely and succeeds.
- `3_u16` widens to `i32` safely and fails.

### `test_try_into_even_number_from_i8`

Tests `i8`:

- `2_i8` widens to `i32` safely and succeeds.
- `3_i8` widens to `i32` safely and fails.

### `test_try_into_even_number_from_u8`

Tests `u8`:

- `2_u8` widens to `i32` safely and succeeds.
- `3_u8` widens to `i32` safely and fails.

## What the tests prove

The 12 tests prove that every public helper:

1. accepts the representative even value `2`;
2. rejects the representative odd value `3`;
3. dispatches through a complete conversion path without a compile-time error.

They also indirectly confirm that:

- the `TryFrom` implementations are visible through `pub use`;
- the crate can be imported as `basics`;
- each helper returns `Result<EvenNumber, ()>` as expected.

## What the tests do not cover

- **Stored value preservation**: A successful result is not unwrapped and its
  `i32` field is not compared with the original value.
- **Negative even values**: for example, `-2` should be accepted.
- **Negative odd values**: for example, `-3` should be rejected.
- **Zero**: `0 % 2 == 0`, so zero is even.
- **Minimum and maximum values**: integer boundaries are not exercised.
- **Narrowing overflow**: `u64`, `u128`, `usize`, and `i128` values outside the
  `i32`/`u32` range are not tested.
- **Actual `TryInto` syntax**: the helpers call `EvenNumber::try_from(...)`;
  no test uses `value.try_into()`.
- **Meaningful errors**: `()` contains no information explaining failure.
- **Invariant construction**: because `EvenNumber` has a public field, external
  code can directly construct `EvenNumber(3)`, bypassing the even-number check.

## Important design observation

`EvenNumber` currently guarantees only that conversions through `TryFrom`
reject odd inputs. It does not guarantee that every reachable `EvenNumber`
contains an even value, because its field is public:

```rust
let not_even = EvenNumber(3);
```

Making the field private would preserve the invariant for code outside the
module, with access provided through a getter or public conversion method.

A more lossless API could store a wider integer type or reject out-of-range
inputs. For example, the standard checked conversion mechanism:

```rust
let narrowed = i32::try_from(value)?;
```

would require an error type capable of representing both parity failure and
range failure.

## 12 tests - all passing

The current tests provide consistent happy-path and rejection-path coverage
for each helper: 12 functions, each checking one even and one odd integer. They
are appropriate for demonstrating `TryFrom` dispatch, but they do not fully
test range preservation or the `EvenNumber` invariant.
