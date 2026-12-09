# Iterator and standard-library examples review

These examples compare the three common ways to create an iterator:
consuming a vector with `into_iter()`, borrowing it with `iter()`, and
mutably borrowing it with `iter_mut()`. They also demonstrate the `any`
consumer, safe first-element access, and direct indexing.

## Quick path

From `01-basics`, run:

```powershell
cargo test --package basics --test examples_in_std_test
cargo test --package basics --test run_all
```

## Iterator ownership modes

| Method | Produced item | Effect on the vector | Main use |
| --- | --- | --- | --- |
| `into_iter()` | `T` | Consumes the collection | Transform or move owned values. |
| `iter()` | `&T` | Borrows immutably | Inspect values while retaining the collection. |
| `iter_mut()` | `&mut T` | Borrows mutably | Update values in place. |

Example:

```rust
let owned = vec![1, 2, 3];
let values = owned.into_iter().collect::<Vec<_>>();

let borrowed = vec![1, 2, 3];
let first = borrowed.iter().next();

let mut changed = vec![1, 2, 3];
for value in changed.iter_mut() {
    *value *= 2;
}
```

After `into_iter()`, `owned` cannot be used because it was moved. After
`iter()`, `borrowed` remains available. After the `iter_mut()` loop ends,
`changed` can be read again.

## Iterator trait and `next`

An iterator implements `Iterator` and produces values with `next()`:

```rust
pub fn get_vec_iter(vec: Vec<i32>) -> impl Iterator<Item = i32> {
    vec.into_iter()
}
```

`next()` returns `Option<Self::Item>`:

- `Some(value)` means another item is available.
- `None` means the iterator is exhausted.

Rust iterators are lazy. Creating an iterator usually does not process the
collection until a consumer such as `collect`, `any`, or a `for` loop runs it.

## Adapters and consumers

An iterator adapter creates another iterator, for example `map` or `filter`.
A consumer completes iteration and produces a non-iterator result, for example
`any`, `collect`, or `count`.

```rust
let found = [1, 2, 3].iter().any(|&value| value == 2);
```

`any`:

1. Calls the closure until it returns `true`.
2. Stops immediately on the first match.
3. Returns `false` when no value matches.

Because `iter()` yields `&i32`, the pattern `|&value|` copies the referenced
`i32` into the closure parameter.

## Standard indexing and safe access

| Operation | Return | Empty input |
| --- | --- | --- |
| `vec.len()` | `usize` | Returns `0`. |
| `vec.first()` | `Option<&T>` | Returns `None`. |
| `vec.first().copied()` | `Option<T>` for `Copy` items | Returns `None`. |
| `vec[0]` | `T` for the indexed expression, typically accessed by borrow when needed | Panics if index `0` does not exist. |

Prefer `first()` when absence is valid. Use indexing only when the non-empty
condition is already guaranteed.

## Every test case

### `test_get_vec_iter`

Input: `vec![1, 2, 3]`.

`get_vec_iter` uses `into_iter()`, so ownership of the vector moves into the
iterator. Repeated `next()` calls produce:

```text
Some(1) -> Some(2) -> Some(3) -> None
```

The final `None` means the iterator is exhausted.

### `test_get_vec_iter_ref`

Input: a borrowed `vec![1, 2, 3]`.

`iter()` yields references instead of owned integers:

```text
Some(&1) -> Some(&2) -> Some(&3) -> None
```

The original vector is not consumed.

### `test_get_vec_iter_mut`

Input: a mutable `vec![1, 2, 3]`.

The test iterates with `iter_mut()` and doubles each value through
dereferencing:

```rust
*value *= 2;
```

Expected vector after iteration: `[2, 4, 6]`.

### `test_get_any_iter`

Input: `vec![1, 2, 3]` passed to the generic `get_any_iter<T>`.

This confirms that a generic owned iterator can expose values of type `T` in
the original order and then finish with `None`.

### `test_any_owned`

Input: `vec![4, 5, 6]`, target `2`.

`into_iter().any(...)` consumes the vector and returns `false` because no value
equals `2`. The vector cannot be reused after this operation.

### `test_any_borrowed`

Input: `vec![1, 2, 3]`.

- Searching for `2` returns `true`.
- Searching for `4` returns `false`.
- The final equality assertion confirms `iter()` did not consume or change
  the vector.

### `test_length_and_first`

Two boundary cases are checked:

```text
[1, 2, 3] -> (3, Some(1))
[]        -> (0, None)
```

This demonstrates that `len()` always returns a count while `first().copied()`
represents absence with `None` instead of indexing and panicking.

### `test_first_with_indexing`

Input: `[1, 2, 3]`.

Direct access with index `0` returns `1`. Indexing is valid here because the
slice is known to contain at least one element.

### `test_first_with_indexing_panics_for_empty_slice`

Input: an empty slice.

`vec[0]` has no element to return, so Rust panics with an index-out-of-bounds
message. `#[should_panic(expected = "index out of bounds")]` verifies that the
panic is intentional and has the expected reason.

### `test_get_odd_values_from_array`

The predicate currently checks whether a value is different from `2`, despite
the helper's name:

```text
[1, 2, 3] -> true
[2, 2, 2] -> false
```

The closure stops at the first match, so this is an existence check rather
than a count or collection of odd values.

### `test_get_even_values_from_array`

The predicate checks whether the array contains `2`:

```text
[1, 2, 3] -> true
[1, 3, 5] -> false
```

It borrows the array and leaves it unchanged.

### `test_get_odd_values_from_vec`

This is the vector form of the "contains a value different from `2`" test:

```text
[1, 2, 3] -> true
[2, 2, 2] -> false
```

### `test_get_even_values_from_vec`

This is the vector form of the "contains `2`" test:

```text
[1, 2, 3] -> true
[1, 3, 5] -> false
```

### `test_get_odd_values_from_array_into_iter`

Although the helper name mentions `into_iter`, its current implementation uses
`arr.iter()`. It verifies the borrowed "contains a value different from `2`"
behavior:

```text
[1, 2, 3] -> true
[2, 2, 2] -> false
```

### `test_get_even_values_from_array_into_iter`

This helper also currently uses borrowed iteration. It verifies the
equals-`2` predicate:

```text
[1, 2, 3] -> true
[1, 3, 5] -> false
```

The functions named `get_odd_values...` currently mean "contains any value
different from `2`," not mathematical oddness. The functions named
`get_even_values...` mean "contains `2`." Their names describe the tutorial's
current sample intent, but production code should use names such as
`contains_non_two` and `contains_two` to match the actual predicate.

## Cross-language comparison

| Rust concept | TypeScript | Java | C# | Python |
| --- | --- | --- | --- | --- |
| `iter().any(...)` | `array.some(...)` | `stream().anyMatch(...)` | `.Any(...)` | `any(...)` |
| `iter_mut()` | Mutating elements directly with loops or `forEach` | Mutable object elements or indexed loop | Indexed loop | Indexed list loop |
| `first()` | `array[0]` returns `undefined` when absent | Optional/stream `findFirst` | LINQ `FirstOrDefault` | `next(iter(...), None)` |
| `into_iter()` ownership | No ownership transfer equivalent | No ownership transfer equivalent | No ownership transfer equivalent | No ownership transfer equivalent |

Rust's owned iteration is different from managed-language iteration because
it can move values out of the original collection, enforced at compile time.

## Important limits

- `any` is short-circuiting; later values are not checked after a match.
- A mutable iterator cannot coexist with another usable borrow of the same
  vector.
- Direct indexing can panic and does not teach absence as part of the API.
- Generic iterator return types expose owned items, while borrowed iterator
  factories must preserve the input reference lifetime.

## Verification checklist

- [x] All 15 focused iterator tests pass.
- [x] Owned, shared, and mutable iteration are demonstrated.
- [x] `any` is compared for owned and borrowed collections.
- [x] Safe and panicking first-element access are tested.
- [x] The suite is included in `run_all.rs`.
