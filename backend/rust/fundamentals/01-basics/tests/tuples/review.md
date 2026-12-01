# Tuples — Review

## What is a tuple?

A tuple is a **fixed-size, heterogeneous** collection. Each position can hold a different type. The type of a tuple is written as `(T1, T2, ...)`, and its length is part of the type.

```rust
let pair: (i32, bool) = (42, true);
```

Key properties:
- **Fixed length** — `(i32, bool)` and `(i32, bool, i32)` are different types
- **Heterogeneous** — each element can be a different type
- **Index access** uses dot notation: `pair.0`, `pair.1`
- **Destructuring** extracts values by pattern: `let (a, b) = pair;`
- The **unit type** `()` is the empty tuple — zero elements, zero size
- A **single-element tuple** `(42,)` needs a trailing comma to distinguish from `(42)` which is just `42` in parentheses

## Module structure

```
src/tuples/
  mod.rs        → re-exports: `mod tuples; pub use tuples::*;`
  tuples.rs     → all functions and the Matrix struct
```

The `mod.rs` uses `pub use tuples::*;` so the public API is `basics::tuples::function_name`, not `basics::tuples::tuples::function_name`.

## Matrix struct

```rust
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Matrix(pub f32, pub f32, pub f32, pub f32);
```

Represents a 2x2 matrix as a tuple struct:

| Field | Meaning |
|-------|---------|
| `.0` (a) | top-left |
| `.1` (b) | top-right |
| `.2` (c) | bottom-left |
| `.3` (d) | bottom-right |

Derives explained:
- **`Debug`** — required by `assert_eq!` to print values on failure
- **`PartialEq`** — required by `assert_eq!` to compare two `Matrix` values
- **`Clone, Copy`** — value semantics; `Copy` enables implicit copying without `.clone()`

Fields are `pub` so integration tests can construct `Matrix(...)` directly.

---

## Test-by-test breakdown

### test_reverse

```rust
let pair = (42, true);
let reversed = reverse(pair);
assert_eq!(reversed, (true, 42));
```

Swaps the two elements of `(i32, bool)`. Accesses by index: `pair.1`, `pair.0`.

### test_swap

```rust
let pair = (42, true);
let swapped = swap(pair);
assert_eq!(swapped, (true, 42));
```

Identical implementation to `reverse`. Tests the same operation under a different name.

### test_first

```rust
let pair = (42, true);
let first_element = first(pair);
assert_eq!(first_element, 42);
```

Extracts element at index `.0` — the first component of the tuple.

### test_second

```rust
let pair = (42, true);
let second_element = second(pair);
assert_eq!(second_element, true);
```

Extracts element at index `.1` — the second component.

### test_long_tuple

```rust
let tuple = long_tuple();
assert_eq!(tuple, (1u8, 2u16, 3u32, 4u64, -1i8, -2i16, -3i32, -4i64, 0.1f32, 0.2f64, 'a', true));
```

Demonstrates a 12-element tuple with **every primitive numeric type**, plus `char` and `bool`. Type suffixes (`u8`, `i64`, `f32`, etc.) are required because Rust can't infer the type of a literal in a tuple position.

### test_nested_tuple

```rust
let tuple = nested_tuple();
assert_eq!(tuple, ((42, true), ('a', 0.2f64)));
```

A tuple whose elements are themselves tuples. Type: `((i32, bool), (char, f64))`.

### test_tuple_of_tuples

```rust
let tuple = tuple_of_tuples();
assert_eq!(tuple, ((1, 2), (3, 4)));
```

Two pairs of `(i32, i32)`. Access would be `tuple.0.0`, `tuple.0.1`, `tuple.1.0`, `tuple.1.1`.

### test_mixed_tuple

```rust
let tuple = mixed_tuple();
assert_eq!(tuple, (42, (true, 'a'), 0.2f64));
```

Three-level nesting: scalar, tuple, scalar. Type: `(i32, (bool, char), f64)`.

### test_empty_tuple

```rust
let tuple = empty_tuple();
assert_eq!(tuple, ());
```

The empty tuple `()` is the **unit type**. It has exactly one value: `()`. Zero bytes at runtime.

### test_single_element_tuple

```rust
let tuple = single_element_tuple();
assert_eq!(tuple, (42,));
```

The trailing comma is **required**. `(42)` without a comma is just the expression `42` in parentheses, type `i32`. `(42,)` is a tuple, type `(i32,)`.

### test_pair_of_pairs

```rust
let tuple = pair_of_pairs();
assert_eq!(tuple, ((42, 43), (44, 45)));
```

Same as `test_tuple_of_tuples` with different values. Redundant but confirms the pattern.

### test_pair

```rust
let tuple = pair();
assert_eq!(tuple, (42, 43));
```

Simple 2-element tuple of `i32`. Same return type as `double_element_tuple`.

### test_double_element_tuple

```rust
let tuple = double_element_tuple();
assert_eq!(tuple, (42, 43));
```

Identical to `test_pair`. Two function names, same implementation.

### test_triple_element_tuple

```rust
let tuple = triple_element_tuple();
assert_eq!(tuple, (42, 43, 44));
```

3-element tuple. Type: `(i32, i32, i32)`. Access: `.0`, `.1`, `.2`.

### test_quadruple_element_tuple

```rust
let tuple = quadruple_element_tuple();
assert_eq!(tuple, (42, 43, 44, 45));
```

4-element tuple. Type: `(i32, i32, i32, i32)`.

### test_quintuple_element_tuple

```rust
let tuple = quintuple_element_tuple();
assert_eq!(tuple, (42, 43, 44, 45, 46));
```

5-element tuple. Demonstrates that tuples can have any arity (unlike some languages that limit to pairs/triples).

### test_destructure_pair

```rust
let pair = (42, 43);
let result = destructure_pair(pair);
assert_eq!(result, (42, 43));
```

The function uses pattern matching: `let (a, b) = pair;`. This extracts both elements into named variables, then reconstructs the tuple. This is the idiomatic way to consume tuple values.

---

## Matrix operations

### test_create_matrix

```rust
let matrix = create_matrix(1.0, 2.0, 3.0, 4.0);
assert_eq!(matrix, Matrix(1.0, 2.0, 3.0, 4.0));
```

Constructs a `Matrix` from four `f32` values. Layout:

```
| 1.0  2.0 |
| 3.0  4.0 |
```

### test_transpose_matrix

```rust
let matrix = create_matrix(1.0, 2.0, 3.0, 4.0);
let transposed = transpose_matrix(matrix);
assert_eq!(transposed, Matrix(1.0, 3.0, 2.0, 4.0));
```

Transpose swaps off-diagonal elements (b and c). Uses pattern destructuring:

```rust
let Matrix(a, b, c, d) = matrix;
Matrix(a, c, b, d)  // swap b and c
```

Result:

```
| 1.0  3.0 |
| 2.0  4.0 |
```

### test_add_matrices

```rust
let matrix1 = create_matrix(1.0, 2.0, 3.0, 4.0);
let matrix2 = create_matrix(5.0, 6.0, 7.0, 8.0);
let result = add_matrices(matrix1, matrix2);
assert_eq!(result, Matrix(6.0, 8.0, 10.0, 12.0));
```

Element-wise addition:

```
| 1  2 |   | 5  6 |   | 1+5  2+6 |   | 6   8  |
| 3  4 | + | 7  8 | = | 3+7  4+8 | = | 10  12 |
```

### test_multiply_matrices

```rust
let matrix1 = create_matrix(1.0, 2.0, 3.0, 4.0);
let matrix2 = create_matrix(5.0, 6.0, 7.0, 8.0);
let result = multiply_matrices(matrix1, matrix2);
assert_eq!(result, Matrix(19.0, 22.0, 43.0, 50.0));
```

Standard 2x2 matrix multiplication:

```
| a1  b1 |   | a2  b2 |   | a1*a2 + b1*c2    a1*b2 + b1*d2 |
| c1  d1 | × | c2  d2 | = | c1*a2 + d1*c2    c1*b2 + d1*d2 |
```

Math:

```
| 1  2 |   | 5  6 |   | 1*5 + 2*7    1*6 + 2*8 |   | 19  22 |
| 3  4 | × | 7  8 | = | 3*5 + 4*7    3*6 + 4*8 | = | 43  50 |
```

### test_scale_matrix

```rust
let matrix = create_matrix(1.0, 2.0, 3.0, 4.0);
let result = scale_matrix(matrix, 2.0);
assert_eq!(result, Matrix(2.0, 4.0, 6.0, 8.0));
```

Multiplies every element by a scalar:

```
| 1  2 |         | 2  4 |
| 3  4 | × 2.0 = | 6  8 |
```

### test_determinant_matrix

```rust
let matrix = create_matrix(1.0, 2.0, 3.0, 4.0);
let result = determinant_matrix(matrix);
assert_eq!(result, -2.0);
```

Determinant of a 2x2 matrix: `a*d - b*c`

```
1.0 * 4.0 - 2.0 * 3.0 = 4.0 - 6.0 = -2.0
```

### test_inverse_matrix

```rust
let matrix = create_matrix(1.0, 2.0, 3.0, 4.0);
let result = inverse_matrix(matrix);
assert_eq!(result, Matrix(-2.0, 1.0, 1.5, -0.5));
```

Inverse of a 2x2 matrix (when determinant is non-zero):

```
|  d/det   -b/det |
| -c/det    a/det |
```

With det = -2.0:

```
|  4/-2    -2/-2 |   | -2.0   1.0 |
| -3/-2     1/-2 | = |  1.5  -0.5 |
```

### test_is_invertible

```rust
let matrix = create_matrix(1.0, 2.0, 3.0, 4.0);
let result = is_invertible(matrix);
assert_eq!(result, true);
```

A matrix is invertible when its determinant is non-zero. Since det = -2.0, it is invertible.

### test_transpose_and_add_matrices

```rust
let matrix1 = create_matrix(1.0, 2.0, 3.0, 4.0);
let matrix2 = create_matrix(5.0, 6.0, 7.0, 8.0);
let result = transpose_and_add_matrices(matrix1, matrix2);
assert_eq!(result, Matrix(6.0, 9.0, 9.0, 12.0));
```

Two steps: transpose matrix1, then add to matrix2.

```
transpose(| 1  2 |) = | 1  3 |
          | 3  4 |     | 2  4 |

| 1  3 |   | 5  6 |   | 6   9 |
| 2  4 | + | 7  8 | = | 9  12 |
```

---

## Rust concepts demonstrated

| Concept | Where |
|---------|-------|
| Tuple indexing `.0`, `.1` | `first`, `second`, `reverse` |
| Tuple destructuring `let (a, b) = ...` | `destructure_pair`, all Matrix functions |
| Empty tuple / unit type `()` | `empty_tuple` |
| Single-element tuple `(T,)` | `single_element_tuple` |
| Nested tuples | `nested_tuple`, `tuple_of_tuples`, `mixed_tuple` |
| Type suffixes on literals | `long_tuple` — `1u8`, `2u16`, etc. |
| Tuple struct | `Matrix(f32, f32, f32, f32)` |
| Tuple struct destructuring | `let Matrix(a, b, c, d) = matrix` |
| `#[derive(Debug, PartialEq)]` for `assert_eq!` | Matrix struct |
| `#[derive(Clone, Copy)]` for value semantics | Matrix struct |
| `pub` fields on tuple struct | Matrix struct — tests can construct directly |
| Function ownership (move semantics) | All functions take tuples by value — tuples are `Copy` for `i32`/`bool` |

---

## 26 tests — all passing

All tests verify pure functions with concrete expected values. No side effects, no I/O.
