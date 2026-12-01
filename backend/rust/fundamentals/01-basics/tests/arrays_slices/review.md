# Arrays & Slices — Review

## Arrays vs Slices

### Array `[T; N]`

A **fixed-size, stack-allocated** collection. The length `N` is part of the type.

```rust
let array: [i32; 5] = [1, 2, 3, 4, 5];
```

- Length is **known at compile time**
- Stored **on the stack** (for reasonable sizes)
- Type includes the length: `[i32; 5]` and `[i32; 3]` are different types
- Elements are accessed by index: `array[0]` (no bounds check in release mode if proven in bounds)

### Slice `&[T]`

A **borrowed view** into a contiguous sequence. It is a **fat pointer**: a pointer to the data plus a runtime length.

```rust
let slice: &[i32] = &array;
```

- Length is known at **runtime**, not compile time
- Does **not own** the data — it borrows it
- Same type `&[i32]` regardless of the underlying container (array, Vec, another slice)
- This module uses `&[i32]` for all function parameters, so it works with any `i32` collection

### Key difference

```rust
fn takes_array(arr: [i32; 5]) {}   // takes ownership of exactly 5 elements
fn takes_slice(arr: &[i32]) {}     // borrows any number of elements
```

The module uses `&[i32]` everywhere, so every function works with arrays of any size.

---

## Module structure

```
src/arrays_slices/
  mod.rs            → re-exports: `mod array_slices; pub use array_slices::*;`
  array_slices.rs   → all functions
```

---

## Function categories

### Category 1: Option-returning functions

These functions return `Option<T>` — `Some(value)` on success, `None` on empty input.

| Function | Return | Empty behavior |
|----------|--------|----------------|
| `first_element` | `Option<i32>` | `None` |
| `last_element` | `Option<i32>` | `None` |
| `array_average` | `Option<f64>` | `None` |
| `array_max` | `Option<i32>` | `None` |
| `array_min` | `Option<i32>` | `None` |

`Option` is idiomatic Rust for "this might not have a value." The caller must handle both cases.

### Category 2: Result-returnting functions

These functions return `Result<T, &'static str>` — `Ok(value)` or `Err("message")`.

| Function | Return | Empty behavior |
|----------|--------|----------------|
| `first_element_result` | `Result<i32, &str>` | `Err("Array is empty")` |
| `last_element_result` | `Result<i32, &str>` | `Err("Array is empty")` |
| `array_length_result` | `Result<usize, &str>` | `Err("Array is empty")` |
| `array_sum_result` | `Result<i32, &str>` | `Err("Array is empty")` |
| `array_average_result` | `Result<f64, &str>` | `Err("Array is empty")` |
| `array_max_result` | `Result<i32, &str>` | `Err("Array is empty")` |
| `array_min_result` | `Result<i32, &str>` | `Err("Array is empty")` |
| `get_by_index_result` | `Result<i32, &str>` | `Err("Index out of bounds")` |
| `is_array_contains` | `Result<bool, &str>` | `Ok(false)` (never errors for non-empty) |

`Result` is used when you want to carry an **error message** explaining why the operation failed.

### Category 3: Nonempty / assertion functions

| Function | Return | Empty behavior |
|----------|--------|----------------|
| `array_length_nonempty` | `usize` | **Panics** with `assert!` |
| `array_sum_nonempty` | `Result<i32, &str>` | `Err("Array is empty")` |
| `array_average_nonempty` | `Result<f64, &str>` | `Err("Array is empty")` |
| `array_max_nonempty` | `Result<i32, &str>` | `Err("Array is empty")` |
| `array_min_nonempty` | `Result<i32, &str>` | `Err("Array is empty")` |

The "nonempty" naming signals the caller: "this function expects a non-empty array." Most still return `Result` rather than panicking (except `array_length_nonempty`).

### Category 4: Safe functions (no empty check)

| Function | Return | Empty behavior |
|----------|--------|----------------|
| `array_length` | `usize` | Returns `0` |
| `array_sum` | `i32` | Returns `0` (identity of addition) |

These functions have a natural result for empty input, so they don't need `Option` or `Result`.

### Category 5: Mutation

| Function | Return | Effect |
|----------|--------|--------|
| `initialize_all_the_same_value` | `Result<(), &str>` | Sets every element to the given value |

Takes `&mut [i32]` — a **mutable borrow**. Uses `iter_mut()` and `*elem = value` to write.

### Category 6: Slice identity functions

| Function | Return | Effect |
|----------|--------|--------|
| `analyze_slice` | `&[i32]` | Returns the same immutable slice |
| `analyze_mut_slice` | `&mut [i32]` | Returns the same mutable slice |

These demonstrate that a function can accept a slice and return it. The lifetime ties the output to the input — the returned reference cannot outlive the borrowed slice.

### Category 7: Memory layout

| Function | Return | Meaning |
|----------|--------|---------|
| `get_array_are_stack_allocated_bytes` | `Result<bool, &str>` | Always `true` for slices |
| `get_array_are_heap_allocated_bytes` | `Result<bool, &str>` | Always `false` for slices |

Uses `std::mem::size_of_val(array)` to get the byte size of the slice contents, then divides by `size_of::<i32>()` to get element count. For a slice, this always equals `array.len()`, so stack returns `true` and heap returns `false`.

**Important**: Once you have a `&[i32]` slice, you cannot tell whether the backing storage was a stack array or a heap `Vec`. The slice itself is just a pointer + length.

---

## Test-by-test breakdown

### test_is_array_contains

```rust
let array = [1, 2, 3, 4, 5];
assert_eq!(is_array_contains(&array, 3).unwrap(), true);
assert_eq!(is_array_contains(&array, 6).unwrap(), false);
```

Linear search through the slice. Returns `Ok(true)` when found, `Ok(false)` when not. The function iterates by index: `for i in 0..array.len()`.

### test_initialize_all_the_same_value

```rust
let mut array = [1, 2, 3, 4, 5];
initialize_all_the_same_value(&mut array, 10).unwrap();
assert_eq!(array, [10, 10, 10, 10, 10]);
```

Mutates the array in place via `&mut [i32]`. Each element is overwritten with the given value.

### test_first_element

```rust
let array = [1, 2, 3, 4, 5];
assert_eq!(first_element(&array), Some(1));
assert_eq!(first_element(&[]), None);
```

Uses `array.first().copied()`. `.first()` returns `Option<&i32>`, `.copied()` turns it into `Option<i32>`.

### test_last_element

```rust
let array = [1, 2, 3, 4, 5];
assert_eq!(last_element(&array), Some(5));
assert_eq!(last_element(&[]), None);
```

Same pattern with `.last().copied()`.

### test_array_length

```rust
let array = [1, 2, 3, 4, 5];
assert_eq!(array_length(&array), 5);
assert_eq!(array_length(&[]), 0);
```

Simple `.len()` call. Works for empty slices too.

### test_array_sum

```rust
let array = [1, 2, 3, 4, 5];
assert_eq!(array_sum(&array), 15);
assert_eq!(array_sum(&[]), 0);
```

Uses `array.iter().copied().sum()`. The empty sum is `0` — the additive identity.

### test_array_average

```rust
let array = [1, 2, 3, 4, 5];
assert_eq!(array_average(&array), Some(3.0));
assert_eq!(array_average(&[]), None);
```

Sum divided by length, cast to `f64`. Returns `None` for empty (can't divide by zero).

### test_array_max

```rust
let array = [1, 2, 3, 4, 5];
assert_eq!(array_max(&array), Some(5));
assert_eq!(array_max(&[]), None);
```

Uses `.iter().copied().max()`. Returns `None` for empty — no maximum of nothing.

### test_array_min

```rust
let array = [1, 2, 3, 4, 5];
assert_eq!(array_min(&array), Some(1));
assert_eq!(array_min(&[]), None);
```

Same pattern with `.min()`.

### test_get_by_index_result

```rust
let array = [1, 2, 3, 4, 5];
assert_eq!(get_by_index_result(&array, 2).unwrap(), 3);
```

Manual bounds check: `if index >= array.len() { Err(...) } else { Ok(array[index]) }`. Index 2 gives the third element (zero-based).

### test_element_result

```rust
let array = [1, 2, 3, 4, 5];
assert_eq!(get_by_index_result(&array, 2).unwrap(), 3);
```

Same as above — tests index access with `Result`.

### test_element_result_out_of_bounds

```rust
let array = [1, 2, 3, 4, 5];
assert!(get_by_index_result(&array, 10).is_err());
```

Index 10 exceeds the array length (5). Returns `Err("Index out of bounds")`.

### test_last_element_result

```rust
let array = [1, 2, 3, 4, 5];
assert_eq!(last_element_result(&array).unwrap(), 5);
```

`Result` version of last element. Uses `.last().copied().ok_or("Array is empty")`.

### test_last_element_result_empty

```rust
let array: [i32; 0] = [];
assert!(last_element_result(&array).is_err());
```

Empty array produces `Err`.

### test_array_sum_result

```rust
let array = [1, 2, 3, 4, 5];
assert_eq!(array_sum_result(&array).unwrap(), 15);
```

`Result` version of sum. Returns `Ok(15)` for non-empty.

### test_array_sum_result_empty

```rust
let array: [i32; 0] = [];
assert!(array_sum_result(&array).is_err());
```

Empty array returns `Err("Array is empty")`, not `Ok(0)`. The function explicitly checks for emptiness.

### test_array_sum_result_large

```rust
let array = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
assert_eq!(array_sum_result(&array).unwrap(), 55);
```

Tests with 10 elements. Sum = 55 (Gauss's formula: n*(n+1)/2 = 10*11/2 = 55).

### test_array_sum_result_negative

```rust
let array = [-1, -2, -3, -4, -5];
assert_eq!(array_sum_result(&array).unwrap(), -15);
```

Negative numbers work correctly.

### test_array_average_result

```rust
let array = [1, 2, 3, 4, 5];
assert_eq!(array_average_result(&array).unwrap(), 3.0);
```

Returns `f64`, so the expected value must be `3.0` not `3`.

### test_array_average_result_empty

```rust
let array: [i32; 0] = [];
assert!(array_average_result(&array).is_err());
```

Division by zero avoided — returns `Err`.

### test_array_average_result_negative

```rust
let array = [-1, -2, -3, -4, -5];
assert_eq!(array_average_result(&array).unwrap(), -3.0);
```

Average of -1 through -5 is -3.0.

### test_array_max_result / test_array_max_result_empty

Same `Result` pattern. Empty returns `Err`, non-empty returns the maximum.

### test_array_min_result / test_array_min_result_empty / test_array_min_result_negative

Same `Result` pattern. Negative test: minimum of `[-1, -2, -3, -4, -5]` is `-5`.

### test_array_sum_nonempty

```rust
let array = [1, 2, 3];
assert_eq!(array_sum_result(&array).unwrap(), 6);
```

Calls `array_sum_result` (not `array_sum_nonempty`). Tests the `Result` variant.

### test_array_sum_empty

```rust
let array: [i32; 0] = [];
assert!(array_sum_result(&array).is_err());
```

Confirms empty array returns `Err`.

### test_array_average_nonempty

```rust
let array = [1, 2, 3];
assert_eq!(array_average_result(&array).unwrap(), 2.0);
```

Average of 1, 2, 3 = 2.0.

### test_array_average_empty

```rust
let array: [i32; 0] = [];
assert!(array_average_result(&array).is_err());
```

Confirms empty returns `Err`.

### test_analyze_slice

```rust
let array = [1, 2, 3, 4, 5];
let slice = analyze_slice(&array);
assert_eq!(slice, &array);
```

The function takes `&[i32]` and returns `&[i32]`. The returned slice is the same view. The `&array` coerces from `&[i32; 5]` to `&[i32]`.

### test_analyze_mut_slice

```rust
let mut array = [1, 2, 3, 4, 5];
let slice = analyze_mut_slice(&mut array);
assert_eq!(slice, &[1, 2, 3, 4, 5]);
```

Takes and returns `&mut [i32]`. The assertion compares against an immutable slice `&[...]` because `&mut [i32]` implements `PartialEq` with `&[i32]`.

### test_get_array_are_stack_allocated_bytes

```rust
let array = [1, 2, 3, 4, 5];
assert_eq!(get_array_are_stack_allocated_bytes(&array).unwrap(), true);
```

`size_of_val(&array)` = 20 bytes (5 * 4 bytes per i32). Divided by `size_of::<i32>()` = 4, gives 5, which equals `array.len()`. Returns `true`.

### test_get_array_are_heap_allocated_bytes

```rust
let array = [1, 2, 3, 4, 5];
assert_eq!(get_array_are_heap_allocated_bytes(&array).unwrap(), false);
```

Same calculation, but the condition is `!= array.len()`, which is `false`. A `&[i32]` slice cannot distinguish stack from heap — the function always returns `false` for slices.

### test_is_array_contains_false / test_is_array_contains_true

Redundant tests splitting the original `test_is_array_contains` into two separate cases — one for found, one for not found.

---

## Rust concepts demonstrated

| Concept | Where |
|---------|-------|
| Slices `&[T]` as function parameters | Every function |
| `Option<T>` for fallible access | `first_element`, `last_element`, `array_average`, `array_max`, `array_min` |
| `Result<T, E>` for error-carrying operations | All `_result` functions |
| `.copied()` to turn `Option<&T>` into `Option<T>` | `first_element`, `last_element`, etc. |
| `.ok_or(err)` to turn `Option<T>` into `Result<T, E>` | `first_element_result`, `last_element_result`, etc. |
| Iterator `.sum()` | `array_sum` |
| Iterator `.max()` / `.min()` | `array_max`, `array_min` |
| Mutable slices `&mut [T]` | `initialize_all_the_same_value`, `analyze_mut_slice` |
| `iter_mut()` and dereference `*elem = value` | `initialize_all_the_same_value` |
| `std::mem::size_of_val` | `get_array_are_stack_allocated_bytes` |
| Lifetime elision | `analyze_slice` — input and output share the same lifetime |
| Array-to-slice coercion `&[T; N]` → `&[T]` | All test calls passing `&array` |
| Type annotation for empty arrays `let array: [i32; 0] = []` | Empty array tests |
| `f64` vs integer literal distinction | Average tests require `3.0` not `3` |
| Index-based iteration `for i in 0..len` | `is_array_contains` |
| `assert!` for panic-on-empty | `array_length_nonempty` |

---

## 36 tests — all passing

Tests cover: happy paths, empty arrays, out-of-bounds access, negative numbers, large arrays, mutable operations, slice identity, and memory layout queries.
