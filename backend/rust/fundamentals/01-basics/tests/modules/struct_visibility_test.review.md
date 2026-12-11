# Struct visibility tests review

These integration tests demonstrate how Rust module visibility applies to
structs, their fields, constructors, and public accessor methods. The examples
also show why a struct returned from a private module can still be used through
a public wrapper function.

## Quick path

From `01-basics`, run:

```powershell
cargo test --package basics --test struct_visibility_test -- --nocapture
```

## Module and struct visibility

The module `visibility_module` is private inside `struct_visibility`. Code
outside `struct_visibility` cannot name that module, but a public function can
return a public type defined inside it. Integration tests therefore use
functions from `basics::modules::struct_visibility` and work with their returned
values without directly importing `visibility_module`.

`OpenBox<T>` is public, and its `contents` field is also public. A caller can
read the field directly with `open_box.contents`. By contrast, `ClosedBox<T>`
is public but its `contents` field is private because it has no `pub` keyword.

Rust applies this visibility rule:

- A public item is visible outside its module only where its enclosing parent
  path is also accessible.
- A public struct does not automatically make all of its fields public.
- A private field is accessible only inside the module where the struct is
  defined and in that module's child modules.
- A public constructor or method is the controlled way to expose creation or
  read access.

`ClosedBox::new` creates a value because it runs inside
`visibility_module`, where the private field can be initialized.
`ClosedBox::contents` exposes immutable read access without making the field
public or allowing callers to replace its value.

## Test-case coverage

### `test_create_open_box`

This test calls `create_open_box()` and receives an `OpenBox<String>` whose
default content is `"Hello"`. It reads `open_box.contents` directly.

What it proves:

- The returned public struct is usable outside the defining module.
- A field declared with `pub` is directly readable by external code.
- The default factory supplies the expected value.

### `test_create_closed_box_default`

This test calls `create_closed_box_default()`, which constructs a
`ClosedBox<i32>` through `ClosedBox::new(42)`. It reads the value through the
public `contents()` method rather than accessing the private field.

What it proves:

- External code can use a public type with private fields.
- Construction of a private-field struct can be delegated to a public
  constructor.
- The public accessor returns a shared reference, so the caller can inspect
  the value without mutating it.
- The default closed box contains `42`.

### `test_create_closed_box_with_contents`

This test passes `42` to `create_closed_box_with_contents`. The wrapper
forwards the argument to `ClosedBox::new`, and the test verifies it through
`contents()`.

What it proves:

- Parameterized construction works for the closed box.
- The private field remains hidden even when external code chooses its
  initial value through a public function.
- The accessor preserves and exposes the supplied value as immutable data.

### `test_create_open_box_with_contents`

This test passes an owned `String` to `create_open_box_with_contents`. The
function moves that value into the public `contents` field, and the test reads
the field directly.

What it proves:

- Open-box construction accepts caller-provided values.
- Passing `String` transfers ownership into the returned struct.
- A public field supports direct access and does not require an accessor.

## Why the returned type is usable

The types `OpenBox` and `ClosedBox` are declared `pub`, while the enclosing
`visibility_module` is private. A public function cannot be used to reveal an
inaccessible private item from another crate, but a public type nested in a
private module can still be used as the opaque result of that function when
its methods and relevant fields are public.

In this example, callers cannot conveniently name
`visibility_module::OpenBox`, yet they can bind and use the returned values.
This lets the module keep construction details local while exposing controlled
APIs.

## Verification checklist

- [x] The focused integration test target compiles.
- [x] All four test cases pass.
- [x] The open struct field is accessed directly.
- [x] The closed struct field is accessed only through a public method.
- [x] The build completes without the previous dead-code warning.
