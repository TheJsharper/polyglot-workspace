# `super`, `self`, and `crate` tests review

These examples demonstrate how Rust resolves items with the same function
name at different levels of a module hierarchy. Instead of only printing the
selected function, each example returns a string that identifies the path it
actually resolved.

## Quick path

From `01-basics`, run:

```powershell
cargo test --package basics --test super_and_self_test -- --nocapture
```

## Module layout

The example defines several functions named `function` in different scopes:

```text
super_and_self
├── function
├── cool
│   └── function
└── my
    ├── function
    └── cool
        └── function
```

The repeated names are valid because each function belongs to a separate
module namespace. The path prefixes tell Rust which definition to call.

## Path rules demonstrated

| Path | Starting point | Result in this example |
| --- | --- | --- |
| `self::function()` | Current module, `my` | `my::function` |
| `function()` | Current lexical module scope | `my::function` |
| `self::cool::function()` | Child module of `my` | `my::cool::function` |
| `super::function()` | Parent of `my` | `function` |
| `crate::modules::super_and_self::cool::function()` | Crate root | `cool::function` |

`crate::` does not mean the file's immediate parent module. It always starts
at the library crate root, so the complete path must include `modules` and
`super_and_self` before reaching the outer `cool` module.

## Test-case coverage

### `test_indirect_call`

The aggregate test expects the five resolutions, in order:

1. `self::function()` resolves inside `my`.
2. Unqualified `function()` also resolves inside `my`.
3. `self::cool::function()` resolves the nested `my::cool`.
4. `super::function()` resolves the parent module function.
5. A `crate::` import resolves the outer `cool::function`.

This test verifies that the helper functions work together and demonstrates
the complete traversal in one result.

### `test_main`

This test verifies that `main()` delegates to `my::indirect_call()` and returns
the same five resolved paths. It keeps the aggregate example usable as a
single entry point.

### `test_function`

This test verifies the parent module's public `function()` independently. It
establishes the value expected when a child uses `super::function()`.

### `test_self_path`

This test compares `self::function()` with an unqualified `function()` call.
Both resolve to the same function in the current `my` module, returning
`"my::function"`.

### `test_nested_self_path`

This test verifies that `self::cool` selects the `cool` module nested directly
inside `my`, rather than the other `cool` module beside `my`.

### `test_super_path`

This test verifies that `super::function()` moves one level outward from `my`
and selects the function in `super_and_self`, not the private function in
`my`.

### `test_crate_path_with_import`

This test verifies an import whose path begins at the crate root. The function
alias `root_function` points to the outer
`super_and_self::cool::function`, demonstrating that `crate::` is independent
of the current module depth.

## Why the returned values matter

The original style printed each selected function. Printing demonstrates
execution visually, but it makes precise automated checks weaker. Returning a
distinct `&'static str` lets each integration test assert the exact module
resolution, including cases with identical function names.

## Verification checklist

- [x] `self::` resolves the current module.
- [x] Unqualified calls resolve the current module.
- [x] `self::` can enter a nested module.
- [x] `super::` resolves the parent module.
- [x] `crate::` resolves from the crate root.
- [x] Every individual demonstration has an assertion.
- [x] The combined traversal is also asserted.
