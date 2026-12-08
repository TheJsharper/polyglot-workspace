# Closures as input parameters tests review

These examples pass closures into generic functions. The trait bound tells the
compiler which call behavior is required: reusable `Fn`, mutable `FnMut`, or
consumable `FnOnce`.

## Quick path

From `01-basics`, run:

```powershell
cargo test --package basics --test closures_capturing_as_input_parameters_test
cargo test --package basics --test run_all
```

## Generic closure parameter

A closure does not have a nameable concrete type. A generic parameter lets
the function accept its compiler-generated type:

```rust
fn apply<F, R>(f: F) -> R
where
    F: FnOnce() -> R,
{
    f()
}
```

| Part | Meaning |
| --- | --- |
| `F` | The anonymous type of the supplied closure. |
| `R` | The generic type returned by the closure and `apply`. |
| `FnOnce() -> R` | The closure accepts no arguments, returns `R`, and may be called once. |
| `f()` | Invokes and, when necessary, consumes the closure. |

## Trait selection

| Trait | Use when | Parameter example |
| --- | --- | --- |
| `Fn` | The closure does not mutate or consume captured state. | `F: Fn(i32) -> i32` |
| `FnMut` | The closure changes captured state between calls. | `mut f: F where F: FnMut(i32) -> i32` |
| `FnOnce` | The closure may move a captured value out of itself. | `F: FnOnce() -> R` |

`FnOnce` is the least restrictive bound because every callable closure can be
called at least once. `FnMut` and `Fn` add stronger reuse guarantees.

## Test-case coverage

| Test | Behavior verified |
| --- | --- |
| `test_apply_closure_to_value` | An `Fn(i32) -> i32` closure transforms a supplied value from `5` to `6`. |
| `test_apply_calls_fn_once_closure` | `apply` returns a `String` moved out of an `FnOnce` closure. |
| `test_apply_to_3_with_non_capturing_closure` | A closure doubles the fixed input `3`. |
| `test_apply_to_3_with_capturing_closure` | A closure captures `offset` and adds it to `3`. |
| `test_create_diary_entry` | A zero-argument closure borrows `greeting`, mutates `farewell`, consumes it, and returns two messages without printing. |
| `test_count_matching_with_capturing_predicate` | A captured-threshold predicate is called through an `Fn` bound for each value. |
| `test_apply_three_times_with_fn_mut_closure` | A stateful closure is called three times; the result is `7` and captured call count is `3`. |
| `test_apply_four_times_with_fn_mut_closure` | Four calls produce `11`, proving the transformed value is threaded between calls. |
| `test_apply_five_times_with_fn_mut_closure` | Five calls produce `16`, demonstrating the same `FnMut` pattern at another repetition count. |

## Language comparison

| Concept | Rust | TypeScript | Java | C# | Python |
| --- | --- | --- | --- | --- | --- |
| Callable parameter | `F: Fn(i32) -> i32` | `(value: number) => number` | `Function<Integer, Integer>` | `Func<int, int>` | `Callable[[int], int]` |
| No-argument action | `F: FnOnce() -> R` | `() => R` | `Supplier<R>` | `Func<R>` | `Callable[[], R]` |
| Mutable capture | `FnMut` with `mut f` | Ordinary closure with mutable lexical variable | Use mutable holder/reference for captured state | Ordinary closure over mutable variable | Usually requires `nonlocal` in a named function |

Rust makes the callable capture guarantee part of the type system. The managed
languages generally infer or permit mutation without separate `Fn` family
traits.

## Important details

- `create_diary_entry` is `FnOnce` because `std::mem::drop(farewell)` moves the
  owned `String` out of the closure.
- The `FnMut` helper parameters are themselves declared `mut f`; invoking a
  mutable closure also mutates the closure value.
- `count_matching` uses `Fn` because the same predicate can be called for every
  input without changing captured state.
- Returning values makes these examples deterministic and easy to test; no
  output capture is required.

## Coverage limits

- Repeated-call helpers are written for three, four, and five calls to make the
  separate stages easy to inspect.
- A generalized `apply_n_times` loop could replace them, but the explicit
  examples are intended for learning call progression.

## Verification checklist

- [x] All 9 focused tests pass.
- [x] `Fn`, `FnMut`, and `FnOnce` parameters are represented.
- [x] Capturing and non-capturing closures are compared.
- [x] Closure results are asserted without `println!`.
- [x] The suite is registered in `Cargo.toml` and `run_all.rs`.
