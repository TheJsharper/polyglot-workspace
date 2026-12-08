# Closures tests review

These examples demonstrate returning closures, capturing values, calling
closures, and comparing explicit and inferred closure syntax. The focused
integration tests verify behavior through `basics::functions`.

## Quick path

From `01-basics`, run:

```powershell
cargo test --package basics --test closures_test -- --nocapture
```

All focused closure tests should pass.

## What a closure is

A closure is an anonymous function that can capture values from the scope where
it was created.

```rust
let closure = move |value: i32| value + offset;
```

| Rust part | Meaning |
| --- | --- |
| `let closure =` | Stores the anonymous function in a variable. |
| `move` | Takes ownership of captured values such as `offset`. |
| `|value: i32|` | Declares the closure argument and its type. |
| `value + offset` | The expression returned when the closure is called. |

The final expression in a Rust function is returned without a `return` keyword.
Adding a semicolon turns it into a statement:

```rust
move |value: i32| value + offset
```

## Syntax comparison

| Concept | Rust | TypeScript | Java | C# | Python |
| --- | --- | --- | --- | --- | --- |
| Anonymous function | `\|x: i32\| x + 1` | `(x: number) => x + 1` | `x -> x + 1` | `x => x + 1` | `lambda x: x + 1` |
| Stored function type | `impl Fn(i32) -> i32` | `(x: number) => number` | `Function<Integer, Integer>` | `Func<int, int>` | Callable, or inferred |
| Capture a surrounding value | Automatic borrow or `move` | Lexical capture | Effectively-final variables | Lexical capture | Lexical capture |
| Explicit argument/return type | `\|x: i32\| -> i32 { x + 1 }` | `(x: number): number => x + 1` | Argument may be typed; return is inferred from context: `(Integer x) -> x + 1` | Parameter and return types may come from a target delegate: `Func<int, int>` | A named function can use `def add(x: int) -> int`; `lambda` has no annotations |

Rust's `move` is primarily about ownership and lifetime. The other languages use
garbage collection or managed references, so their ordinary closures do not
need a direct `move` equivalent.

## Capture modes

| Example | Behavior |
| --- | --- |
| `get_closure_annotated` | Explicit argument and return types, with owned capture. |
| `get_closure_unannotated` | Explicit argument type with inferred return type. |
| `get_closure_move` | Demonstrates the `move` keyword directly. |
| `get_closure_inferred` | Infers the argument and return types from the function signature and body. |
| `get_closure_multi_param` | Accepts two arguments and captures an outer value. |
| `get_closure_multi_param_move` | Demonstrates multi-parameter syntax with explicit `move` capture. |

All four return the closure from a function. Therefore they need owned capture
of `outer_var`; otherwise the closure could borrow a local value that is
dropped when the function returns.

## Test-case coverage

| Test group | Cases verified |
| --- | --- |
| `test_example_closure` | Adding a captured offset to negative, zero, and positive inputs. |
| `test_get_multiplier_closure` | Multiplication with a negative input and two positive inputs. |
| `test_get_subtractor_closure` | Subtraction of a captured value, including a negative input. |
| `test_get_divider_closure` | Integer division, including truncation of `-1 / 2` to `0`. |
| `test_get_modulo_closure` | Integer remainder, including Rust's signed negative remainder behavior. |
| `test_get_power_closure` | Squaring negative and positive values. |
| `test_get_negator_closure` | Negation of negative, positive, and zero values. |
| `test_get_longer_closure` | Returning the greater of the input and captured value, including equality. |
| `test_get_shorter_closure` | Returning the lesser of the input and captured value, including equality. |
| `test_get_closure_annotated` | Explicitly annotated closure types and captured-variable addition. |
| `test_get_closure_unannotated` | Inferred closure return type with the argument type annotated. |
| `test_get_closure_move` | Explicit ownership capture with `move`. |
| `test_get_closure_inferred` | Fully inferred closure argument and return types. |
| `test_get_closure_multi_param` | Two closure arguments added to a captured value. |
| `test_get_closure_multi_param_move` | Two-argument closure using explicit owned capture. |

## Type and return details

- `impl Fn(i32) -> i32` means the function returns some closure that can be
  called repeatedly, accepts one `i32`, and returns one `i32`.
- The similar signature in TypeScript is `(value: number) => number`.
- In Java, a close equivalent is `Function<Integer, Integer>`.
- In C#, the close equivalent is `Func<int, int>`.
- In Python, the type is commonly described with
  `Callable[[int], int]`.
- Rust infers `i` as `i32` in `get_closure_inferred` from the declared
  `impl Fn(i32) -> i32` return type.
- `Fn` does not consume the closure's captured values when called, so the same
  closure can be called multiple times in each test.

## Important numeric behavior

Rust integer operators differ from floating-point arithmetic:

- `/` performs integer division and truncates toward zero.
- `%` computes a remainder whose sign follows the dividend. Therefore
  `-1 % 3` is `-1`.
- `pow` expects a `u32` exponent. The example currently converts its `i32`
  parameter with `as`, which requires callers to understand the risk of
  passing a negative exponent.
- Arithmetic can overflow in debug and optimized builds differ unless
  overflow behavior is explicitly handled.

## Coverage limits

The tests explain normal closure behavior, but they do not yet cover every
edge case:

- Zero is not used as the divisor or modulo operand.
- Multiplication, division, subtraction, and power results are not tested near
  `i32::MIN` or `i32::MAX`.
- `get_power_closure` does not test a negative exponent input before its cast
  to `u32`.
- Captured owned values such as `String` are not demonstrated; the examples
  use copyable `i32` values.

## Verification checklist

- [x] All 15 focused closure tests pass.
- [x] Returned closures own captured local values.
- [x] Negative, zero, positive, and equality cases are represented where
      relevant.
- [x] Closure argument and return type syntax is covered.
- [ ] Overflow and invalid arithmetic inputs are defined if these examples
      become production-oriented APIs.
