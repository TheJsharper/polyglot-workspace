# Searching through iterators tests review

These examples compare iterator search consumers across vectors, arrays,
slices, and generic owned iterators. They demonstrate when a search returns
the matching value, its index, or a transformed value.

## Quick path

From `01-basics`, run:

```powershell
cargo test --package basics --test searching_through_iterators_test
cargo llvm-cov --package basics --test searching_through_iterators_test --summary-only
cargo test --package basics --test run_all
```

Focused source coverage is complete for
`src/functions/searching_through_iterators.rs`: 100% line, function, and
region coverage.

## Search consumers

| Method | Result | Input to predicate | Main use |
| --- | --- | --- | --- |
| `find` | `Option<Item>` | Reference to an item while searching | Return the first matching item. |
| `position` | `Option<usize>` | Each item by value from the iterator | Return the first matching zero-based index. |
| `find_map` | `Option<B>` | Each iterator item | Search and transform in one operation. |

All three consumers stop after the first result.

## Reference detail

For borrowed containers:

```rust
vec.iter()
```

the iterator produces `&i32`. `find` passes `&&i32` to its predicate because the
predicate receives a reference to the iterator item. A pattern such as
`|&&item|` extracts the integer:

```rust
vec.iter().find(|&&item| item == value).copied()
```

For an owned iterator:

```rust
vec.into_iter()
```

the iterator produces `i32`. The `find` predicate receives `&i32`, while
`find_map` receives the owned `i32` directly according to its generic item
contract:

```rust
iter.into_iter().find(|&item| item == value)
iter.into_iter().find_map(|item| ...)
```

## Every test case

### `test_find_from_vec`

Input: `vec![1, 2, 3, 4, 5]`.

- Searching for `3` returns `Some(3)`.
- Searching for `6` returns `None`.

The vector is borrowed, searched with `iter()`, and remains available. The
matched reference is copied into an owned `i32` for the return value.

### `test_find_from_array`

Input: `[1, 2, 3, 4, 5]`.

- Searching for `3` returns `Some(3)`.
- Searching for `6` returns `None`.

This verifies the same borrowed `find` behavior for an array rather than a
vector.

### `test_find_from_slice`

Input: the slice `&[1, 2, 3, 4, 5]`.

It verifies that a dynamically sized slice supports the same first-match
search and returns `Option<i32>`.

### `test_find_from_iter`

Input: owned `Vec<i32>::into_iter()` iterators.

- Searching a fresh iterator for `3` returns `Some(3)`.
- Searching another fresh iterator for `6` returns `None`.

A second iterator is created because `find` consumes the iterator as it
advances.

### `test_find_position_from_vec`

Input: `vec![1, 2, 3, 4, 5]`.

- `3` occurs at zero-based position `2`.
- `6` has no position, so the result is `None`.

The helper returns the index instead of copying the matched value.

### `test_find_position_from_array`

Input: `[1, 2, 3, 4, 5]`.

The array case verifies the same zero-based `position` behavior and the absent
target result.

### `test_find_position_from_slice`

Input: the slice `&[1, 2, 3, 4, 5]`.

It confirms `position` works for slices and returns `Some(2)` for `3`.

### `test_find_position_from_iter`

Input: two owned vector iterators.

- The iterator containing `3` reports position `2`.
- The missing search returns `None`.

This proves the generic `IntoIterator<Item = i32>` bound can accept an owned
iterator without relying on a concrete collection type.

### `test_find_map_from_array`

Input: `[1, 2, 3, 4, 5]`.

The closure receives `&i32`:

- It returns `Some(x)` when `x == 3`.
- It returns `None` for every other value, allowing `find_map` to continue.
- Searching for `6` consumes the search and returns `None`.

`find_map` combines filtering and transformation in one pass.

### `test_find_map_from_slice`

Input: the slice `&[1, 2, 3, 4, 5]`.

It verifies the same borrowed-item `find_map` contract for a slice:
`Some(3)` for a successful search and `None` for an absent target.

### `test_find_map_from_iter`

Input: owned vector iterators.

Unlike the array and slice helpers, this closure receives an owned `i32`.
Searching for `3` returns `Some(3)`, while searching for `6` returns `None`.

## `find` versus `any`

Both methods short-circuit, but their results differ:

```rust
let exists = values.iter().any(|&x| x == 3);
let value = values.iter().find(|&&x| x == 3);
```

- `any` answers whether a match exists.
- `find` returns the first matching item.
- `position` returns where the match occurred.
- `find_map` returns a transformed first match.

## Cross-language comparison

| Rust | TypeScript | Java | C# | Python |
| --- | --- | --- | --- | --- |
| `find` | `array.find(...)` | `stream().filter(...).findFirst()` | LINQ `.FirstOrDefault(...)` | `next((x for x in values if ...), None)` |
| `position` | `array.findIndex(...)` | `IntStream.range(...).filter(...).findFirst()` | `.Select(...).FirstOrDefault(...)` with an explicit index representation | `next((i for i, x in enumerate(values) if ...), None)` |
| `find_map` | `map` followed by `find` | `map` followed by `filter`/`findFirst` | `Select` followed by filtering/`FirstOrDefault` | `next((result for x in values if ...), None)` |

## Coverage and limits

- [x] All 11 focused tests pass.
- [x] Successful and absent searches are tested.
- [x] Vectors, arrays, slices, and generic owned iterators are covered.
- [x] `find`, `position`, and `find_map` reference levels are demonstrated.
- [x] Focused module coverage is 100% for lines, functions, and regions.
- [ ] Custom transformations with non-`Copy` output values can be added as a
      future lesson.
