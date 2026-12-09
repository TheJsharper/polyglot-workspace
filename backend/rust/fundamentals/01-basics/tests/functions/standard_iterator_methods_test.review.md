# Standard iterator method tests review

These examples apply standard `Iterator` consumers directly: `find`, `rfind`,
`position`, and `find_map`. They show borrowed results, short-circuiting,
index lookup, parsing, and the difference between finding the first and last
match.

## Quick path

From `01-basics`, run:

```powershell
cargo test --package basics --test standard_iterator_methods_test
cargo test --package basics --test run_all
```

## Method summary

| Method | Result | Search direction | Stops early |
| --- | --- | --- | --- |
| `find` | First `Option<Item>` satisfying the predicate | Left to right | Yes |
| `rfind` | Last `Option<Item>` satisfying the predicate | Right to left | Yes, after the last match is found |
| `position` | `Option<usize>` for the first match | Left to right | Yes |
| `find_map` | First transformed `Option<B>` | Left to right | Yes |

`rfind` requires an iterator that can iterate from both ends, such as the
`Iter` returned by a slice's `iter()`.

## `find` predicate reference level

For an iterator over `&i32`, `find` receives a reference to that iterator
item. This means its predicate sees `&&i32`:

```rust
values.iter().find(|&&value| value % 2 == 0)
```

The pattern `|&&value|` extracts the copyable `i32`. The returned item remains
`&i32`, so it borrows the value from the original slice.

## Every test case

### `test_find_first_even`

Input `[1, 2, 4, 6]` contains several even values. `find` returns the first:
`Some(&2)`.

Input `[1, 3, 5]` has no even value, so the result is `None`.

### `test_find_last_even`

Input `[1, 2, 4, 6]` is searched from the right. `rfind` returns the last even
value, `Some(&6)`.

When no value matches, the result is `None`.

### `test_find_first_even_position`

Input `[1, 3, 4, 6]` has its first even value at zero-based index `2`.
`position` therefore returns `Some(2)`.

Input `[1, 3, 5]` has no matching position and returns `None`.

### `test_parse_first_positive`

The `find_map` closure performs parsing and filtering in one step:

```rust
value
    .parse::<i32>()
    .ok()
    .filter(|parsed| parsed.is_positive())
```

For `["bad", "-2", "7", "9"]`:

1. `"bad"` cannot be parsed.
2. `"-2"` parses but is rejected because it is not positive.
3. `"7"` parses as a positive integer and becomes the result.
4. `"9"` is not visited because the method short-circuits.

The second input has no positive parsed value, so it returns `None`.

### `test_find_stops_after_first_match`

The helper accepts an `FnMut(i32) -> bool` predicate and increments `visited`.
For `[1, 2, 3, 4, 5]`:

- The predicate checks `1`.
- The predicate checks `2`.
- The match is found, so values `3`, `4`, and `5` are not checked.

The test verifies both `Some(&2)` and `visited == 2`.

## `find` versus related consumers

```rust
values.iter().find(|&&x| x == 2);       // Option<&i32>
values.iter().position(|&x| x == 2);    // Option<usize>
values.iter().any(|&x| x == 2);         // bool
values.iter().find_map(|x| x.checked_add(1)); // first transformed result
```

Use:

- `find` when the original matching item is needed.
- `position` when its index is needed.
- `any` when only existence is needed.
- `find_map` when search and transformation happen together.

## Language comparison

| Rust | TypeScript | Java | C# | Python |
| --- | --- | --- | --- | --- |
| `find` | `array.find` | `stream().filter(...).findFirst()` | LINQ `.First(...)`/`.FirstOrDefault(...)` | `next(generator, None)` |
| `rfind` | `array.findLast` | Reverse stream or list traversal | `.Last(...)` | `next(...)` over `reversed(values)` |
| `position` | `array.findIndex` | Indexed stream operation | `.Select(...).First...` | `next((i for i, x in enumerate(...)), None)` |
| `find_map` | `find` plus mapping | `map` plus `filter`/`findFirst` | `Select` plus `FirstOrDefault` | generator with conversion/filter |

## Verification checklist

- [x] All 5 focused standard iterator-method tests pass.
- [x] Found and missing cases are covered.
- [x] `find`, `rfind`, `position`, and `find_map` are demonstrated.
- [x] Short-circuiting is verified by counting visited values.
- [x] Borrowed `&&T` predicate patterns are explained.
