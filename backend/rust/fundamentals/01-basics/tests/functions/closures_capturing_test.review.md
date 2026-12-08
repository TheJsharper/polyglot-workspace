# Capturing closures tests review

These examples demonstrate how Rust closures capture values by ownership,
copying, immutable reference, and mutable reference. They also show why a
closure that changes captured state implements `FnMut`, not only `Fn`.

## Quick path

From `01-basics`, run:

```powershell
cargo test --package basics --test closures_capturing_test
cargo test --package basics --test run_all
```

The focused target runs 14 tests, and `run_all` includes the same suite.

## Closure return syntax

Rust can return a closure using `impl` plus a closure trait:

```rust
pub fn add_offset(offset: i32) -> impl Fn(i32) -> i32 {
    move |value: i32| value + offset
}
```

| Part | Meaning |
| --- | --- |
| `impl Fn(i32) -> i32` | Returns some callable value accepting and returning `i32`. |
| `move` | Moves captured values into the closure. |
| `\|value: i32\|` | Declares the closure argument. |
| `value + offset` | The closure's returned result; the final expression has no semicolon. |

The closure is returned implicitly because it is the function's final
expression. Returning an owned value is necessary when the closure must remain
valid after the factory function exits.

## Capture comparison

| Capture style | Example | Result |
| --- | --- | --- |
| Owned copy | `move \|\| count` | The closure owns a copied `i32`. |
| Owned `String` | `move \|\| color.clone()` | The closure owns `color`. |
| Snapshot from reference | `let color = color.clone(); move \|\| color.clone()` | The returned closure owns a copy and does not retain the input reference. |
| Live mutable borrow | `\|\| { *count += 1; *count }` | The closure mutates the caller's `count`; it implements `FnMut`. |

## `Fn` versus `FnMut`

| Trait | Captured state | Callable repeatedly |
| --- | --- | --- |
| `Fn` | Does not mutate captured state | Yes |
| `FnMut` | Mutates captured state through a mutable borrow or owned mutable value | Yes, but the closure binding must be `mut` |
| `FnOnce` | May consume captured state | At least once; possibly only once |

For a live counter:

```rust
let mut count = 0;
let mut increment = || {
    count += 1;
    count
};

assert_eq!(increment(), 1);
assert_eq!(increment(), 2);
```

`increment` must be mutable because calling it mutates the `count` reference
stored inside the closure.

When that closure is returned from a function, the lifetime `'_` connects the
returned closure to the borrowed input:

```rust
pub fn counter(count: &mut i32) -> impl FnMut() -> i32 + '_ {
    || {
        *count += 1;
        *count
    }
}
```

The caller can read `count` again only after the closure is dropped, because
the closure still holds its mutable borrow.

## Syntax comparison

| Concept | Rust | TypeScript | Java | C# | Python |
| --- | --- | --- | --- | --- | --- |
| Simple capture | `move \|x\| x + offset` | `(x) => x + offset` | `x -> x + offset` | `x => x + offset` | `lambda x: x + offset` |
| Function result type | `impl Fn(i32) -> i32` | `(x: number) => number` | `Function<Integer, Integer>` | `Func<int, int>` | `Callable[[int], int]` |
| Mutable capture | `let mut inc = \|\| { count += 1; }` | `let inc = () => { count += 1; }` | Java requires an effectively-final outer variable, so direct reassignment is not allowed | `Action inc = () => count++;` | `def inc(): ...` with `nonlocal count` |
| Owned capture | `move` | No direct ownership equivalent | No direct ownership equivalent | No direct ownership equivalent | No direct ownership equivalent |

The other languages normally use managed references or garbage collection.
Rust additionally tracks ownership, borrowing, and lifetimes at compile time.

## Test-case coverage

| Test group | Cases verified |
| --- | --- |
| `test_get_capturing_closure` | A single closure parameter uses a captured `i32`. |
| `test_get_capturing_closure_multi_param` | Two closure parameters are combined with one captured `i32`. |
| `test_get_capturing_from_param` | An owned `String` is moved into the closure and cloned when called. |
| `test_get_capturing_from_param_ref` | A borrowed `String` is copied before the returned closure owns it. |
| `test_get_capturing_from_param_ref_multi` | The same owned-snapshot pattern is repeated to demonstrate reusable source shape. |
| `test_get_capturing_from_param_ref_multi_move` | `format!` creates an owned `String` before `move` captures it. |
| `test_get_capturing_from_param_reborrow` | A borrowed `String` is copied, preventing the returned closure from holding the original borrow. |
| `test_get_capturing_from_param_mut_count` | The current integer is copied and formatted by an `Fn` closure. |
| `test_get_capturing_from_param_mut_count_ref` | The copied snapshot is increased once before capture. |
| `test_get_capturing_from_param_mut_count_ref_multi` | The copied snapshot is increased twice before capture. |
| `test_get_capturing_from_param_mut_count_ref_multi_move` | The same transformed snapshot is captured directly by a final `move` expression. |
| `test_get_mutable_counter_closure` | An `FnMut` closure increments a live mutable reference three times; the final outer value is `3`. |
| `test_get_consuming_closure` | An `FnOnce` closure moves a captured `Box<i32>` out of itself and returns it. |
| `test_get_contains_closure` | An `Fn` closure owns a captured `Vec<i32>` and can search it multiple times. |

Several snapshot examples intentionally have similar code. Their purpose is to
teach distinct spelling choices—local binding versus final expression,
`clone` versus formatting, and reference input versus owned input—not to
introduce different runtime behavior.

## Important details

- Passing `&mut i32` to a function does not itself force the returned closure to
  implement `FnMut`. These snapshot functions read the value once and then
  capture an owned copy, so they return `Fn`.
- `get_mutable_counter_closure` returns `FnMut` because it mutates the original
  value on every call.
- `i32` is `Copy`; assigning `let count: i32 = *count` creates an owned value
  without moving anything out of the reference.
- `String` is not `Copy`, so these examples use `clone()` or `format!()` before
  the closure escapes the function.
- A closure with a mutable borrow cannot outlive the referenced variable.

## Coverage limits

- The examples use one `String` and one integer reference; nested or concurrent
  mutable references are outside this lesson.
- Thread-safe captures (`Send` and `Sync`) are not covered.
- Capturing a zero or negative mutable counter is not different from
  incrementing a positive value, so only the zero-to-three transition is
  tested for the stateful example.

## Verification checklist

- [x] All 14 focused capturing-closure tests pass.
- [x] Owned `String`, `Box`, and `Vec` captures are demonstrated alongside copied `i32` values.
- [x] Returning borrowed-snapshot and owned-closure patterns are compared.
- [x] `FnMut`, `FnOnce`, mutable closure bindings, and borrowed lifetimes are covered.
- [x] The test target is registered in `Cargo.toml` and `run_all.rs`.
