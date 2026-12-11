# Module hierarchy tests review

These integration tests demonstrate how Rust maps modules to files and
directories, how nested modules form a hierarchy, and how private items can be
used internally while remaining hidden from external callers.

## Quick path

From `01-basics`, run:

```powershell
cargo test --package basics --test hierarchy_accessible_test -- --nocapture
```

## File and module layout

```text
src/modules/
├── hierarchy.rs
└── hierarchy/
    ├── my.rs
    ├── split.rs
    ├── file_demo.rs
    ├── nested/
    │   ├── nested.rs
    │   └── inaccessible.rs
    └── folder_demo/
        ├── mod.rs
        ├── nested_file.rs
        └── private_tools.rs
```

This layout demonstrates several module declaration styles:

- `pub mod file_demo;` loads `hierarchy/file_demo.rs` using Rust's conventional
  file lookup.
- `pub mod folder_demo;` loads `hierarchy/folder_demo/mod.rs` as a directory
  module.
- `folder_demo::nested_file` is declared from `folder_demo/mod.rs` and loads a
  sibling file inside the folder.
- `#[path = "..."]` explicitly connects `hierarchy.rs` to files that do not
  follow the default placement or module filename.

`my.rs` demonstrates a custom nested path by connecting `pub mod nested` to
`nested/nested.rs`. That file then declares its private `inaccessible` child
module.

## Visibility rules

Rust module and item visibility controls the public path available to
integration tests:

- `pub` exposes an item when every parent module in the path is also visible.
- A function without `pub` is private to its module and descendants.
- A private module can still contain a public function, but external code
  cannot reach it through the private module path.
- A public wrapper inside an authorized parent module can expose a result from
  private implementation details without revealing the private path.

For example, `inaccessible::public_function()` is public inside its private
module, but the integration test reaches it only through
`indirect_inaccessible_access()`.

The folder example applies the same rule to
`folder_demo/private_tools.rs`: the file module is private and is used through
`folder_demo::indirect_private_access()`.

## Test-case coverage

### `test_my_functions`

This test verifies the public function in `my.rs` and the public wrapper around
its private function.

- `my::function()` returns `"called my::function"`.
- `my::indirect_access()` returns the public function's value and the private
  `private_function()` value.

The test proves that external callers cannot need direct access to a private
function when the module exposes a controlled wrapper.

### `test_nested_functions_and_private_wrappers`

This test covers three paths in the nested file hierarchy:

- `my::nested::function()` verifies the public function loaded from
  `nested/nested.rs`.
- `indirect_private_access()` verifies both the public and private functions
  in that nested module.
- `indirect_inaccessible_access()` verifies the public wrapper around the
  private `inaccessible` child module.

The result distinguishes file placement from visibility: a public item inside
a private module is still inaccessible through a direct external path.

### `test_file_module_and_cross_file_access`

This test demonstrates a conventional single-file module,
`hierarchy/file_demo.rs`.

`describe_file_module()` identifies the file that defines it.
`combine_with_nested_module()` then uses `super::my::nested::function()` from a
sibling branch and combines both values.

This verifies:

- Conventional `pub mod file_demo;` file discovery.
- Access from one module file to another nested module.
- Use of `super::` to begin from the shared parent hierarchy module.

### `test_folder_module_and_nested_file`

This test demonstrates a directory module rooted at `folder_demo/mod.rs`.

It verifies:

- The directory's root module is loaded from `mod.rs`.
- `nested_file.rs` is exposed as a public child module.
- `private_tools.rs` remains private and can be reached only through the
  public `indirect_private_access()` wrapper.

This shows how a folder can contain both public and implementation-only source
files.

### `test_split_file_collects_across_hierarchy`

This test calls a public function in `split.rs`. That function uses the
hierarchy's sibling and nested modules to collect six results:

1. A value defined by the split module.
2. The public function from `my.rs`.
3. The public function returned through `my::indirect_access`.
4. The private function returned through that same wrapper.
5. The public function from `my/nested/nested.rs`.
6. The private-module result returned through a wrapper.

The test demonstrates how a coordinating module can consume public APIs from
several files without reaching private items directly.

## `mod` declaration versus filesystem path

Declaring a module does not recursively expose every file in its directory.
Each source file intended as a module must be declared by a parent:

```rust
pub mod nested_file;
mod private_tools;
```

The first declaration makes the child path public; the second keeps it internal
to the parent module. Similarly, `#[path = "..."]` changes only where Rust
loads the module source; it does not change the declared visibility.

## Verification checklist

- [x] Single-file modules are covered.
- [x] Directory modules with `mod.rs` are covered.
- [x] Nested files are covered.
- [x] Custom `#[path]` declarations are explained.
- [x] Private functions are tested through public wrappers.
- [x] Private child modules are tested through authorized parent code.
- [x] Cross-file module access is asserted.
- [x] All five integration test cases have explicit expected values.
