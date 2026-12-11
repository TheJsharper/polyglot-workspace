# `use` declaration tests review

These integration tests demonstrate several ways to bring module items into
scope in Rust. The examples compare module-level imports, grouped imports,
aliases, function-scoped imports, and fully qualified paths.

## Quick path

From `01-basics`, run:

```powershell
cargo test --package basics --test use_declaration_test -- --nocapture
```

## How `use` works

A `use` declaration creates a local name for an item that already exists. It
does not copy or move the item, and it does not change the item's visibility.
The target item must still be visible at the place where it is imported.

In `use_declaration.rs`, `deeply` is private to the parent module, while its
`nested` module and helper functions are public. Because the import is written
inside the same parent module, this module can access `deeply` and bring its
public nested functions into scope.

The module-level declaration:

```rust
use self::deeply::nested::{add as nested_add, hello};
```

demonstrates several important details:

- `self::` starts from the current module.
- `{add, hello}` groups multiple imports from the same path.
- `add as nested_add` gives an imported item a local alias.
- The imported names are available throughout the module.

An imported name can also be limited to a function or block:

```rust
use self::deeply::nested::multiply;
```

This declaration exists inside `use_scoped_import`, so `multiply` is available
only within that function's scope.

A `use` declaration is optional. A caller may use the complete path directly:

```rust
self::deeply::nested::format_greeting(name)
```

Direct paths are useful for one-off references or when keeping a namespace
visible makes the source more explicit.

## Test-case coverage

### `test_return_value_from_nested`

The test calls `return_value_from_nested()` and expects
`"Hello from deeply nested module"`.

Inside the function, `hello()` is available because it was imported at module
scope. This verifies that a grouped module-level `use` declaration can bring a
function from a nested module into the surrounding scope.

### `test_grouped_import_with_alias`

The test calls `use_grouped_import(4, 7)` and expects `11`.

The example imports the nested `add` function as `nested_add`. The alias:

- Avoids the longer nested path at the call site.
- Can make the imported function's role clearer.
- Prevents a name collision if another `add` item is present in this scope.

The test also confirms that grouped `use` syntax can import and rename an item
within the same declaration.

### `test_function_scoped_import`

The test calls `use_scoped_import(6, 3)` and expects `18`.

`multiply` is imported inside the function that uses it. This limits the
imported name to that function, avoiding an unnecessary module-wide name.
Function-scoped imports are useful for local dependencies or less frequently
used items.

### `test_fully_qualified_path`

The test calls `use_fully_qualified_path("Rust")` and expects
`"Hello, Rust!"`.

The function uses `self::deeply::nested::format_greeting` directly instead of
adding a `use` declaration. This verifies that full paths and imported names
resolve to the same kind of module items and can be selected according to
readability and scope needs.

## Relative path choices

The source uses `self::deeply` because `deeply` belongs to the current
`use_declaration` module:

- `self::` begins at the current module.
- `super::` begins at the parent module.
- `crate::` begins at the crate root.

Using `crate::deeply` would be incorrect here because `deeply` is not declared
at the crate root. It is nested under `modules::use_declaration`.

## Verification checklist

- [x] The focused integration test target is documented.
- [x] Module-level imports are covered.
- [x] Grouped imports and aliases are covered.
- [x] Function-scoped imports are covered.
- [x] Fully qualified relative paths are covered.
- [x] All four test cases verify returned values.
