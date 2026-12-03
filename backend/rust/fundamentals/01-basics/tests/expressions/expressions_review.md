# Expressions - Test Review

[expressions_test.rs](./expressions_test.rs) contains eight tests for the
examples in [expresssions.rs](../../src/expressions/expresssions.rs). They cover
expression values, blocks, function pointers, and closures.

## How to run the tests

From `backend\rust\fundamentals`, run:

```powershell
cargo test --manifest-path 01-basics\Cargo.toml --test expressions_test
```

The latest focused run passed: **8 passed, 0 failed**. Add `-- --nocapture`
to see output printed by passing tests.

## Test-by-test explanation

### `test_evaluate_expression`

Calls `evaluate_expression()`, which computes `2 + 2` and prints the result.
The test passes if the function completes without panicking; it does not
capture or assert the printed text.

### `test_discarded_expressions`

Asserts that `discarded_expressions()` returns `5`. The expressions `x;`,
`x + 1;`, and `15;` are evaluated and discarded; none changes the binding
`x`. The final `x` has no semicolon, so it is returned.

### `test_block_expression`

Asserts that `block_expression()` returns `155`. The block calculates
`x_squared = 25` and `x_cubed = 125` for `x = 5`. Its final expression,
`x_cubed + x_squared + x`, has no trailing semicolon, so the block yields
`125 + 25 + 5 = 155`.

### `test_semicolon_block_expression`

Calls `semicolon_block_expression()` to obtain a closure, calls that closure,
and asserts that the result is `10`. The current block ends in `2 * x` without
a semicolon, so it produces the `u32` value `10`. The returned closure
captures that value and casts it to `i32` when called.

Despite the function and test names, this test does **not** demonstrate a
semicolon causing a block to return `()`.

### `test_get_operation`

Calls `get_operation()` to obtain a function pointer, then verifies that
calling it with `3` returns `6`. The pointer refers to the `double` function.

### `test_make_multiplier`

Calls `make_multiplier(3)` to obtain a closure that captures the factor `3`.
Calling the closure with `4` returns `12`, which the test checks.

### `test_get_closure_operation`

Calls `get_closure_operation()` to obtain a function pointer. The function
creates a non-capturing closure, stores it in a variable, and returns it as a
function pointer. The test checks that calling it with `3` returns `6`.

### `test_make_stored_multiplier`

Calls `make_stored_multiplier(3)` to obtain a capturing closure stored in a
variable before it is returned. The test checks that calling it with `4`
returns `12`.

## Coverage limits

- The printing test does not assert stdout.
- Each returned callable is checked with one input. Zero, other factors, and
  multiplication overflow are not tested.
- No test currently verifies a semicolon-terminated block returning `()`.
- The expressions tests also run as part of [run_all.rs](../run_all.rs).
