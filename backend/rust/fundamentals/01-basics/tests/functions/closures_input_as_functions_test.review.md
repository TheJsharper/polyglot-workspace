# Closures and functions as inputs review

Rust accepts regular function items and closures through the same `Fn` family
trait bounds when their arguments and return types match. This lesson uses
return values and assertions instead of printing, making each callable's
behavior directly testable.

## Quick path

From `01-basics`, run:

```powershell
cargo test --package basics --test closures_input_as_functions_test
cargo test --package basics --test run_all
```

## Function and closure compatibility

A named function:

```rust
fn square(value: i32) -> i32 {
    value * value
}
```

and a closure:

```rust
let add_four = |value: i32| value + 4;
```

can both be passed to:

```rust
fn apply_function<F>(value: i32, f: F) -> i32
where
    F: Fn(i32) -> i32,
{
    f(value)
}
```

They have different concrete types, but both implement the same callable trait
contract: accept one `i32`, return one `i32`, and leave the callable reusable.

## Callable choices

| Helper | Bound | Purpose |
| --- | --- | --- |
| `call_me` | `FnOnce() -> R` | Calls a closure or function once and returns its result. |
| `call_twice` | `Fn() -> R` | Requires a reusable callable and returns two results. |
| `apply_function` | `Fn(i32) -> i32` | Passes a value to either a function or closure. |

`FnOnce` can consume captured state, so it is suitable for the closure that
moves a `String` into its result. `Fn` is required when the helper calls the
same callable more than once.

## Test-case coverage

| Test | Cases verified |
| --- | --- |
| `test_call_me` | A closure moves a captured `String` and returns it through `FnOnce`. |
| `test_call_me_with_function` | A named function with no arguments returns a static string. |
| `test_call_twice_with_capturing_closure` | A capturing closure is called twice and returns equivalent owned strings. |
| `test_apply_function_with_function_item` | A regular `square` function is passed as an `Fn(i32) -> i32` argument. |
| `test_apply_function_with_closure` | A closure captures an offset and handles the same parameter and return types. |

## Language comparison

| Concept | Rust | TypeScript | Java | C# | Python |
| --- | --- | --- | --- | --- | --- |
| Callback with one integer | `F: Fn(i32) -> i32` | `(value: number) => number` | `IntUnaryOperator` or `Function<Integer, Integer>` | `Func<int, int>` | `Callable[[int], int]` |
| Named function as callback | Pass `square` directly | Pass `square` directly | Method reference: `Calculator::square` | Method group: `Calculator.Square` | Pass `square` directly |
| One-shot callback | `FnOnce` | No equivalent call-once marker | No equivalent marker in the interface | No equivalent marker in the delegate | No equivalent marker in `Callable` |

Other languages normally describe only the callable signature. Rust's
`Fn`/`FnMut`/`FnOnce` bounds also describe how captured ownership and mutation
affect repeated calls.

## Important details

- A function item has no captured environment, so it commonly satisfies
  `Fn`, `FnMut`, and `FnOnce`.
- A closure that consumes a non-`Copy` captured value may satisfy only
  `FnOnce`.
- A closure that only reads or copies captured values can implement `Fn`.
- `call_twice` requires `Fn`, not `FnOnce`, because invoking an `FnOnce`
  closure the second time is not guaranteed to be valid.

## Verification checklist

- [x] All 5 focused tests pass.
- [x] Both regular functions and closures are passed as inputs.
- [x] `Fn` and `FnOnce` bounds are demonstrated with return values.
- [x] Capturing and non-capturing callables are covered.
- [x] The suite is registered in `Cargo.toml` and `run_all.rs`.
