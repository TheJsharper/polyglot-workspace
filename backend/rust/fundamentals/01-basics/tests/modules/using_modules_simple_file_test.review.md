# Module-visibility tests review

These integration tests demonstrate how Rust modules organize names and
restrict access to functions. They cover ordinary public items, private items,
restricted visibility, nested modules, and public wrapper functions.

## Quick path

From `01-basics`, run:

```powershell
cargo test --test using_modules_simple_file_test -- --nocapture
```

## Module visibility model

Rust items are private by default. An item without a visibility keyword can be
used in its defining module and by its descendants, but not from unrelated
code outside the module.

The example uses these visibility levels:

| Visibility | Meaning in this example |
| --- | --- |
| `pub` | Accessible wherever the enclosing module is accessible. |
| `pub(self)` | Accessible only inside the current module; equivalent to private. |
| `pub(super)` | Accessible inside the parent module and its descendants. |
| `pub(in path)` | Accessible only within the specified ancestor module. |
| `pub(crate)` | Accessible from any module in the current crate, but not from another crate. |
| No keyword | Private to the defining module and its descendants. |

Visibility also flows through the complete module path. Marking an item
`pub(crate)` does not make a private parent module externally reachable.
Likewise, `pub` does not bypass a private parent module.

## Test-case coverage

### `test_indirect_access`

The test calls `my_module::indirect_access_private(6)` and expects `12`.

`private_function` is private, so the integration test cannot call it
directly. Instead, the public `indirect_access_private` wrapper calls it from
inside `my_module`.

This test proves that a public API can use private implementation details
without exposing those details to callers.

### `test_public_functions_accept_parameters_and_return_values`

This test verifies five public paths:

- `my_module::function(4)` returns `5`.
- `my_module::public_function("Rust")` returns `"Hello, Rust!"`.
- `my_module::nested::nested_function(3)` returns `9`.
- `my_module::nested::function(9)` returns `8`.
- `my_module::nested::call_private_function(7)` returns `17`.

The first two calls show that public functions can receive values and return
computed results. The nested calls show that integration tests can traverse a
public nested module.

The two functions named `function` do not conflict because one belongs to
`my_module` and the other belongs to `my_module::nested`.

The final assertion demonstrates controlled access again:
`nested::private_function` is not public, but `call_private_function` is public
and delegates to it.

### `test_restricted_nested_functions_are_reachable_through_parent`

The test calls `my_module::call_public_function_in_my_mod(5)` and expects
`(25, 35)`.

Inside the parent module, the wrapper calls:

- `nested::public_function_in_my_mod(5)`, restricted with
  `pub(in crate::modules::using_modules_simple_file::my_module)`.
- `nested::public_function_in_super_mod(5)`, restricted with `pub(super)`.

Both functions are reachable from their parent `my_module`, but integration
tests cannot call either restricted function directly. The tuple confirms
that `pub(in path)` and `pub(super)` permit the intended parent-level access.

### `test_private_nested_functions_are_reachable_through_parent`

The test calls `my_module::call_private_nested(3)` and expects `(12, 15)`.

`private_nested` is private, but functions inside `my_module` can access it.
Its `function` multiplies the input by four, while `restricted_function`
multiplies it by five.

Even though `restricted_function` is declared `pub(crate)`, the private
`private_nested` parent still prevents an external crate from reaching it.
The wrapper makes only the returned results available.

### `test_run_examples`

The test calls `run_examples(2, "Rust")` and expects:

```text
Hello, Rust! 2 3 4 1 54 42
```

The seven values demonstrate:

1. `"Hello, Rust!"` comes from the public formatting function.
2. `2` comes from the file-level private `function`.
3. `3` comes from `my_module::function`.
4. `4` comes from indirect access to a private function.
5. `1` comes from `my_module::nested::function`.
6. `54` is the combined result `25 + 29` from the two parent-restricted
   nested functions when called with `2`.
7. `42` comes from the crate-visible function.

This combined test also shows how fully qualified module paths disambiguate
functions with the same name.

## Visibility boundaries intentionally not tested directly

The source includes commented examples of calls that must fail compilation.
They cannot be part of a passing integration test because Rust rejects them
at compile time:

- Private functions in `my_module` or `my_module::nested`.
- Functions restricted with `pub(in path)`.
- The private `my_module::private_nested` module.
- Items below that private module, even when an item itself has broader
  visibility.

The public wrapper functions test these boundaries safely by showing that the
hidden code can still be reached from its authorized module.

## Verification checklist

- [x] The focused integration test target is documented.
- [x] Public nested functions are covered.
- [x] Private implementation functions are covered through public wrappers.
- [x] `pub(super)`, `pub(in path)`, and `pub(crate)` behavior is explained.
- [x] Private parent-module restrictions are explained.
- [x] Module paths are shown to disambiguate duplicate names.
