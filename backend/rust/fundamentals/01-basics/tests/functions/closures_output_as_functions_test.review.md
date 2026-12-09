# Closures as function outputs review

Functions can return closures without naming their anonymous concrete types by
using `impl Fn`, `impl FnMut`, or `impl FnOnce`. The returned closure owns the
captured state needed after its factory function returns.

## Quick path

From `01-basics`, run:

```powershell
cargo test --package basics --test closures_output_as_functions_test
cargo test --package basics --test run_all
```

## Returning an anonymous closure type

```rust
pub fn create_reusable_closure(message: String) -> impl Fn() -> String {
    move || message.clone()
}
```

| Part | Meaning |
| --- | --- |
| `impl Fn() -> String` | The concrete anonymous type is hidden behind its callable behavior. |
| `move` | Moves `message` into the closure so it survives the factory call. |
| `message.clone()` | Preserves ownership and permits repeated calls. |

A function cannot return `Fn` directly without indirection because `Fn` is a
trait, not a concrete type. `impl Fn` tells Rust to infer and hide the one
concrete closure type returned by this function.

## Output trait selection

| Factory | Returned bound | Captured state | Repeated calls |
| --- | --- | --- | --- |
| `create_reusable_closure` | `impl Fn() -> String` | Owns a `String` and clones it | Yes |
| `create_counter_closure` | `impl FnMut() -> i32` | Mutates owned `count` | Yes, with a mutable closure binding |
| `create_consuming_closure` | `impl FnOnce() -> String` | Moves the owned `String` out | No guarantee after the first call |
| `create_fn` | `impl Fn() -> String` | Returns a reusable trait-name message | Yes |
| `create_fnmut` | `impl FnMut() -> String` | Canonical `FnMut` output signature with owned text | Yes through a mutable binding |
| `create_fnonce` | `impl FnOnce() -> String` | Canonical one-shot output signature with owned text | No guarantee after the first call |
| `create_message_formatter` | `impl Fn(&str) -> String` | Reuses a captured prefix and separator for different inputs | Yes |
| `create_accumulator_closure` | `impl FnMut(i32) -> i32` | Combines each input with persistent total state | Yes, with a mutable binding |
| `create_resource_consumer` | `impl FnOnce(i32) -> (i32, Vec<i32>)` | Consumes an owned boxed slice into a result | Once |

## Test-case coverage

| Test | Cases verified |
| --- | --- |
| `test_create_reusable_closure` | The returned `Fn` produces the same captured message twice. |
| `test_create_counter_closure` | The returned `FnMut` preserves state and returns `5`, `6`, and `7`. |
| `test_create_consuming_closure` | The returned `FnOnce` consumes its captured `String` and returns it once. |
| `test_create_fn_returns_reusable_trait_message` | The canonical `Fn` factory can be called twice. |
| `test_create_fnmut_returns_mutable_trait_message` | The canonical `FnMut` factory produces its text through a mutable binding. |
| `test_create_fnonce_returns_consuming_trait_message` | The canonical `FnOnce` factory produces its text once. |
| `test_create_message_formatter` | A configured reusable closure formats multiple subjects. |
| `test_create_accumulator_closure` | Stateful closure calls produce totals `13`, `17`, and `17`. |
| `test_create_resource_consumer` | A one-shot closure consumes boxed data, returns the calculated sum and original values. |

## Capture and call syntax

```rust
let mut next = create_counter_closure(4);
let value = next();
```

The closure binding is `mut` because calling an `FnMut` closure mutates state
stored inside the closure.

```rust
let consume = create_consuming_closure(String::from("once"));
let result = consume();
```

The `consume` binding itself does not need `mut`; calling it moves the closure
or its owned capture, so a second call would not compile.

## Language comparison

| Concept | Rust | TypeScript | Java | C# | Python |
| --- | --- | --- | --- | --- | --- |
| Return a callback | `impl Fn() -> String` | `(): string` | `Supplier<String>` | `Func<string>` | `Callable[[], str]` |
| Stateful callback | `impl FnMut() -> i32` | Function closing over mutable state | A mutable holder plus `Supplier<Integer>` | `Func<int>` over mutable state | Nested function with `nonlocal` state |
| One-shot callback | `impl FnOnce() -> String` | Not represented by its function type | Not represented by the interface | Not represented by the delegate | Not represented by `Callable` |
| Own captured data | `move` plus ownership rules | Managed lexical environment | Garbage-collected references and effective-final captures | Managed lexical environment | Managed lexical environment |

Rust's return bounds encode whether the returned callable can be invoked more
than once and whether it can mutate its captured state.

## Common compile errors

- Returning `Fn` directly without `impl` requires a concrete or boxed type.
- Returning a closure that borrows a local variable fails unless the captured
  lifetime remains valid; `move` transfers ownership into the closure.
- Calling an `FnMut` closure requires a mutable binding.
- Calling an `FnOnce` closure again can produce a moved-value error.
- Declaring `impl FnMut()` does not force the closure to mutate; it permits
  mutation. `create_fnmut` teaches the signature, while
  `create_accumulator_closure` demonstrates actual state mutation.
- `Box<[i32]>` uses owned slice data. `into_vec()` converts that captured
  resource into a `Vec<i32>` while consuming the box.

## Coverage limits

- Dynamic selection of different closure concrete types would require a trait
  object such as `Box<dyn Fn(...)>`.
- Thread-safe bounds such as `Send` and `Sync` are not covered.
- Negative or overflow behavior for the counter is not specified by this
  lesson.

## Verification checklist

- [x] All 9 focused tests pass.
- [x] Returned `Fn`, `FnMut`, and `FnOnce` closures are demonstrated.
- [x] Repeatability and captured-state behavior are asserted.
- [x] Captures survive the factory functions through `move`.
- [x] The suite is registered in `Cargo.toml` and `run_all.rs`.
