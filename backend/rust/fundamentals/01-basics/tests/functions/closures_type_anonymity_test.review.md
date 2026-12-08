# Closure type anonymity tests review

Each closure expression has a unique compiler-generated type, even when two
closures have the same signature. These examples show why generic parameters
bounded by `Fn`, `FnMut`, or `FnOnce` describe that anonymous type safely.

## Quick path

From `01-basics`, run:

```powershell
cargo test --package basics --test closures_type_anonymity_test
cargo test --package basics --test run_all
```

## Why generics are required

The following closures both implement `Fn(i32) -> i32`, but their concrete
types differ:

```rust
let add = |value: i32| value + 1;
let multiply = |value: i32| value * 3;
```

An ordinary named parameter type is not available for either closure.
Instead, a function accepts a generic type `F` bounded by the required trait:

```rust
fn transform<F>(value: i32, f: F) -> i32
where
    F: Fn(i32) -> i32,
{
    f(value)
}
```

`F` means "accept any concrete type that satisfies this behavior." Rust
specializes the function for each closure type at compile time.

## Closure trait hierarchy

| Trait | Capture behavior | Calls |
| --- | --- | --- |
| `Fn` | Captures by immutable reference or copies values without mutation or consumption. | Repeatedly, through an immutable closure binding. |
| `FnMut` | May mutate captured values. | Repeatedly, through a mutable closure binding. |
| `FnOnce` | May consume captured values. | At least once; the closure can become unusable afterward. |

In simplified terms, every `Fn` closure is also callable as `FnMut` and
`FnOnce`, while an `FnOnce` closure is not necessarily `Fn` or `FnMut`.

## Test-case coverage

| Test | Behavior verified |
| --- | --- |
| `test_generic_function_accepts_different_closure_types` | Two distinct anonymous closure types both satisfy the same `Fn(i32) -> i32` bound. |
| `test_apply_once_accepts_closure_that_consumes_a_value` | The closure moves a `String` into shared storage and is accepted as `FnOnce`. |
| `test_apply_twice_accepts_mutating_closure` | A captured counter changes between calls, requiring `FnMut`. |
| `test_repeat_accepts_reusable_fn_closure` | One `Fn() -> String` closure is called three times without consuming its captured prefix. |
| `test_collect_updates_accepts_fn_mut_closure` | Four stateful transformations produce `[2, 4, 7, 11]`. |
| `test_consume_once_accepts_fn_once_closure` | An owned `String` is moved out of the closure and returned. |

## Language comparison

| Concept | Rust | TypeScript | Java | C# | Python |
| --- | --- | --- | --- | --- | --- |
| Anonymous callable | Unique closure type implementing `Fn` traits | Function type | Lambda with a functional-interface target | Delegate | `Callable` |
| Generic callback | `F: Fn(i32) -> i32` | `function<T>(f: (x: number) => number)`; closure types are structural | `Function<Integer, Integer>` | `Func<int, int>` | `Callable[[int], int]` |
| Consume captured owned value | `FnOnce` | Not represented in the function type | Not represented in the interface | Not represented in the delegate | Not represented in `Callable` |
| Stateful callback | `FnMut` | Ordinary mutable lexical closure | Mutable holder if captured state must change | Ordinary mutable lexical closure | `nonlocal` for rebinding state |

Rust encodes capture and repeatability guarantees in the callable trait.
TypeScript, Java, C#, and Python usually describe only the input/output
signature, not whether calling consumes the closure.

## Generic versus `impl Trait`

These signatures are closely related:

```rust
fn transform<F>(value: i32, f: F) -> i32
where
    F: Fn(i32) -> i32,
{
    f(value)
}

fn transform_impl(value: i32, f: impl Fn(i32) -> i32) -> i32 {
    f(value)
}
```

`impl Trait` is useful shorthand for a single anonymous parameter. A named
generic `F` is clearer when the type must be referred to more than once or
when multiple relationships between parameters need to be expressed.

## Coverage limits

- Only single-argument transformations and zero-argument callbacks are shown.
- Closures and custom callable structs can share the same trait bounds, but
  custom structs are outside this lesson.
- Thread-safety bounds such as `Send` and `Sync` are not yet included.

## Verification checklist

- [x] All 6 focused tests pass.
- [x] Distinct closure values satisfy one generic trait bound.
- [x] `Fn`, `FnMut`, and `FnOnce` are demonstrated.
- [x] Repeated, mutable, and consuming calls are asserted.
- [x] Named generics are compared with `impl Trait`.
