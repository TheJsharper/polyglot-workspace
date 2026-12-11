# Local path dependency tests review

This nested Cargo package demonstrates a local path dependency. Its manifest
declares the parent `basics` crate as:

```toml
basics = { path = "../.." }
```

`../..` is relative to `src/cargo_deps_demo/Cargo.toml` and resolves to
`01-basics`, where the parent package manifest is located. Running Cargo from
this directory therefore builds an independent `cargo-deps-demo` package that
depends on the `basics` library.

## Quick path

From `01-basics/src/cargo_deps_demo`, run:

```powershell
cargo test
```

Run only tests whose names match a pattern:

```powershell
cargo test dependency
```

Cargo runs unit tests next to the library source and each file in `tests/` as
a separate integration-test crate. Integration tests call the library through
its public API, just as an external dependent package would.

## Test-case coverage

### Unit test: `dependency_values_have_expected_count`

This test is embedded in `src/lib.rs` inside a `#[cfg(test)]` module. Unit
tests are compiled only during test builds and are suitable for checking
implementation details close to the code.

It verifies that the dependency API returns all three expected values.

### `test_local_path_dependency_values`

The demo imports public modules from the parent crate and calls:

- `file_demo::describe_file_module()`
- `file_demo::combine_with_nested_module()`
- `folder_demo::nested_file::describe_nested_file()`

The assertions prove that Cargo found the local `basics` dependency, compiled
it, linked its library, and exposed the public module APIs.

### `test_parent_dependency_is_available`

This test verifies that all values obtained through the parent dependency are
non-empty. It provides a simple end-to-end availability check for the nested
package's public API.

### `test_dependency_summary_is_consistent`

This is a second integration-test crate in
`tests/dependency_summary_test.rs`. Each file in `tests/` is compiled
separately and can import only public items from the package.

The test verifies the result count and distinctive content from the parent
crate's file, nested, and folder modules.

## Package boundary

The nested package is separate from the parent `basics` package:

- It has its own `Cargo.toml`, package name, source root, tests, and lockfile.
- The parent crate does not automatically include files from this nested
  package in its library.
- The dependency direction is `cargo-deps-demo -> basics`.
- A path dependency changes neither the parent API's visibility nor its source
  layout; only public parent items can be imported.

## Verification checklist

- [x] The nested package has an independent manifest.
- [x] The parent crate is declared as a local path dependency.
- [x] Public parent modules are imported by the nested library.
- [x] A unit test is located beside the library implementation.
- [x] Multiple integration-test files are located under `tests/`.
- [x] Every returned dependency value is asserted.
- [x] Dependency availability is tested.
