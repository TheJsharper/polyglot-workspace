# Structs — Review

## What is a struct?

A struct is a **named, heterogeneous** collection of fields. Unlike tuples, each field has a **name** and a **type**. Rust has three kinds:

### Regular struct

```rust
struct Point {
    x: i32,
    y: i32,
}
```

Named fields. You create one with `Point { x: 5, y: 6 }` and access with `point.x`.

### Tuple struct

```rust
struct Pair(i32, i32);
```

Like a tuple, but with a **name**. Fields are accessed by index: `pair.0`, `pair.1`. Useful when you want a named type but don't need field names.

### Unit struct

```rust
struct Marker;
```

Zero fields, zero size. Used as type-level markers. Not used in this module.

---

## Visibility

By default, struct fields are **private** — invisible outside the module.

```rust
// BAD — fields are private
pub struct Rectangle {
    top_left: Point,       // private!
    bottom_right: Point,   // private!
}
```

Tests in another crate can't access `rectangle.top_left`. The fix:

```rust
// GOOD — fields are public
pub struct Rectangle {
    pub top_left: Point,       // accessible
    pub bottom_right: Point,   // accessible
}
```

The `pub` on the struct makes the **type** public. The `pub` on each field makes that **field** public. Both are needed.

---

## Traits and #[derive(...)]

A **trait** defines a set of methods a type must implement. `#[derive(...)]` auto-generates the implementation.

### Debug

Enables `{:?}` formatting for printing:

```rust
println!("{:?}", Point { x: 5, y: 6 });
// Output: Point { x: 5, y: 6 }
```

**Required by `assert_eq!`** — when an assertion fails, it must print both values so you see what's different.

### PartialEq

Enables `==` and `!=`. Compares every field:

```rust
let a = Point { x: 5, y: 6 };
let b = Point { x: 5, y: 6 };
assert_eq!(a == b, true);  // all fields match
```

**Required by `assert_eq!`** — it uses `==` internally.

### Clone

Enables `.clone()` to create an explicit deep copy:

```rust
let alice = Person { name: "Alice".to_string(), age: 30 };
let bob = alice.clone();  // new String allocated on heap
```

For `Person`, cloning the `String` field allocates new heap memory — it's not a pointer copy.

### Copy

A marker trait meaning "copying is just copying bits." Types with `Copy` are **implicitly copied** on assignment instead of moved:

```rust
let a = Point { x: 5, y: 6 };
let b = a;        // a is COPIED (not moved) because Point is Copy
println!("{:?}", a);  // still valid!
```

Without `Copy`, `let b = a;` would **move** `a` into `b`, and `a` would become unusable.

**Only types whose fields are all `Copy` can be `Copy`**:
- `Point` has `i32` fields → `i32` is `Copy` → `Point` can be `Copy`
- `Pair` has `i32` fields → same → `Pair` can be `Copy`
- `Person` has a `String` field → `String` is NOT `Copy` → `Person` cannot be `Copy`
- `Rectangle` has `Point` fields → `Point` is `Copy` → `Rectangle` could be `Copy` (not derived here, but valid)

---

## Module structure

```
src/structures/
  mod.rs            → re-exports: `mod structures; pub use structures::*;`
  structures.rs     → all structs and functions
```

The `mod.rs` uses `pub use structures::*;` so the public API is `basics::structures::Person`, not `basics::structures::structures::Person`.

---

## Struct-by-struct breakdown

### Person

```rust
#[derive(Debug, PartialEq, Clone)]
pub struct Person {
    pub name: String,
    pub age: u8,
}
```

A named struct with two fields. `name` is a `String` (heap-allocated, owned), `age` is a `u8` (0–255, fits in one byte).

**Why no `Copy`**: `String` owns heap data. Copying a `String` requires allocating new memory and copying bytes — that's what `Clone` does. `Copy` only works for types whose values are just bits in place (like `i32`, `f64`, `bool`).

### Pair

```rust
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Pair(pub i32, pub i32);
```

A **tuple struct** — the fields have no names, just positions `.0` and `.1`. It's a named tuple: `Pair(3, 4)` instead of `(3, 4)`. The `pub` on each field lets external code construct `Pair(3, 4)` directly.

### Point

```rust
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
```

A regular struct with named fields. Represents a 2D coordinate. Used as a building block for `Rectangle`.

### Rectangle

```rust
#[derive(Debug, PartialEq, Clone)]
pub struct Rectangle {
    pub top_left: Point,
    pub bottom_right: Point,
}
```

A struct whose fields are **other structs**. A rectangle is defined by its two opposite corners. This demonstrates **composition** — building complex types from simpler ones.

**Why no `Copy`**: Not included, but valid. Both `Point` fields are `Copy`, so `Rectangle` could derive `Copy` too.

---

## Test-by-test breakdown

### test_create_person

```rust
let person = create_person("Alice".to_string(), 30);
assert_eq!(person.name, "Alice");
assert_eq!(person.age, 30);
```

Constructs a `Person` via the `create_person` function. Tests field access: `person.name` returns a `&str` via auto-deref coercion (comparing `String` with `"Alice"` works because `String` implements `PartialEq<&str>`).

### test_create_pair

```rust
let pair = create_pair(3, 4);
assert_eq!(pair.0, 3);
assert_eq!(pair.1, 4);
```

Constructs a `Pair` tuple struct. Field access uses **dot-index** notation: `pair.0`, `pair.1`. This is the same syntax as tuple indexing — tuple structs behave like named tuples.

### test_create_point

```rust
let point = create_point(5, 6);
assert_eq!(point.x, 5);
assert_eq!(point.y, 6);
```

Constructs a `Point` with named fields. Access uses **dot-name** notation: `point.x`, `point.y`.

### test_create_rectangle

```rust
let top_left = create_point(1, 2);
let bottom_right = create_point(3, 4);
let rectangle = create_rectangle(top_left, bottom_right);
assert_eq!(rectangle.top_left.x, 1);
assert_eq!(rectangle.top_left.y, 2);
assert_eq!(rectangle.bottom_right.x, 3);
assert_eq!(rectangle.bottom_right.y, 4);
```

Demonstrates **nested struct access**: `rectangle.top_left.x` chains through two structs. The `create_rectangle` function takes `Point` values by value (move/copy), not by reference. Since `Point` is `Copy`, the original `top_left` and `bottom_right` variables remain valid after being passed in.

### test_print_rectangle

```rust
let top_left = create_point(1, 2);
let bottom_right = create_point(3, 4);
let rectangle = create_rectangle(top_left, bottom_right);
let rectangle_str = print_rectangle(&rectangle);
assert_eq!(rectangle_str, "Rectangle { top_left: Point { x: 1, y: 2 }, bottom_right: Point { x: 3, y: 4 } }");
```

Tests the `print_rectangle` function, which returns a formatted `String`. The function uses `format!` with nested calls to `print_point`:

```rust
format!(
    "Rectangle {{ top_left: {}, bottom_right: {} }}",
    print_point(&rectangle.top_left),
    print_point(&rectangle.bottom_right)
)
```

Note the **double braces** `{{` and `}}` in the format string — single braces `{}` are placeholders for values, so literal braces must be escaped by doubling them.

### test_print_point

```rust
let point = create_point(5, 6);
let point_str = print_point(&point);
assert_eq!(point_str, "Point { x: 5, y: 6 }");
```

Tests `print_point`, which uses `format!` to produce a human-readable string. Takes `&Point` (a borrow) — doesn't take ownership, so `point` is still usable after the call.

### test_print_pair

```rust
let pair = create_pair(3, 4);
let pair_str = print_pair(&pair);
assert_eq!(pair_str, "Pair(3, 4)");
```

Tests `print_pair`. Note the output format uses parentheses `Pair(3, 4)` — matching the tuple struct syntax — not braces like the named structs.

### test_print_person

```rust
let person = create_person("Alice".to_string(), 30);
let person_str = print_person(&person);
assert_eq!(person_str, "Person { name: Alice, age: 30 }");
```

Tests `print_person`. The format string uses `{}` (Display-like) for `name` and `age`. `String` implements `Display`, so it prints without quotes. `u8` also implements `Display`, printing as a number.

---

## Function patterns

### Constructor functions

Each struct has a `create_*` function that takes individual values and returns the struct:

```rust
pub fn create_person(name: String, age: u8) -> Person {
    Person { name, age }    // shorthand: field name == parameter name
}
```

This uses **field init shorthand** — when the field name matches the variable name, you can write `{ name, age }` instead of `{ name: name, age: age }`.

### Print functions

Each struct has a `print_*` function that takes a **borrow** (`&T`) and returns a `String`:

```rust
pub fn print_point(point: &Point) -> String {
    format!("Point {{ x: {}, y: {} }}", point.x, point.y)
}
```

Taking `&Point` instead of `Point` means the caller **keeps ownership** — the function reads but doesn't consume. This is idiomatic: read-only operations should borrow, not take ownership.

---

### test_rect_area

```rust
let top_left = create_point(1, 2);
let bottom_right = create_point(4, 6);
let rectangle = create_rectangle(top_left, bottom_right);
let area = rect_area(&rectangle);
assert_eq!(area, 12);
```

Calculates the area of a rectangle using nested struct destructuring:

```rust
let Rectangle {
    top_left: Point { x: x1, y: y1 },
    bottom_right: Point { x: x2, y: y2 },
} = rectangle;
(x2 - x1).abs() * (y2 - y1).abs()
```

With the test values: `(4 - 1).abs() * (6 - 2).abs() = 3 * 4 = 12`. The `.abs()` ensures the area is positive regardless of which corner has larger coordinates.

### test_square

```rust
let top_left = create_point(1, 2);
let size = 3.0;
let rectangle = square(top_left, size);
assert_eq!(rectangle.top_left.x, 1);
assert_eq!(rectangle.top_left.y, 2);
assert_eq!(rectangle.bottom_right.x, 4);
assert_eq!(rectangle.bottom_right.y, 5);
```

Creates a square by casting `f32` size to `i32` and adding it to both coordinates: `bottom_right.x = top_left.x + size`, `bottom_right.y = top_left.y + size`. The function signature is `fn square(top_left: Point, size: f32) -> Rectangle`. With size 3.0: bottom_right = (1+3, 2+3) = (4, 5).

### test_square_area

```rust
let top_left = create_point(1, 2);
let size = 3.0;
let rectangle = square(top_left, size);
let area = rect_area(&rectangle);
assert_eq!(area, 9);
```

Combines `square` and `rect_area`: a 3x3 square has area 9. Demonstrates function composition — the output of `square` feeds directly into `rect_area`.

### test_square_print

```rust
let top_left = create_point(1, 2);
let size = 3.0;
let rectangle = square(top_left, size);
let rectangle_str = print_rectangle(&rectangle);
assert_eq!(rectangle_str, "Rectangle { top_left: Point { x: 1, y: 2 }, bottom_right: Point { x: 4, y: 5 } }");
```

Verifies that a square created via `square()` prints correctly through `print_rectangle`. Confirms the `bottom_right` coordinates match the square calculation.

---

## Rust concepts demonstrated

| Concept | Where |
|---------|-------|
| Named struct with fields | `Person`, `Point`, `Rectangle` |
| Tuple struct | `Pair(pub i32, pub i32)` |
| Field visibility `pub` | All structs — fields are public for test access |
| `#[derive(Debug)]` for `assert_eq!` printing | All structs |
| `#[derive(PartialEq)]` for `==` comparison | All structs |
| `#[derive(Clone)]` for `.clone()` deep copy | All structs |
| `#[derive(Copy)]` for implicit copy on assignment | `Pair`, `Point` (not `Person` — has `String`) |
| Nested struct composition | `Rectangle` contains `Point` |
| Chained field access | `rectangle.top_left.x` |
| Field init shorthand `{ name, age }` | All `create_*` functions |
| `format!` with escaped braces `{{ }}` | All `print_*` functions |
| Borrowed parameters `&T` for read-only | All `print_*` functions |
| `String` to `&str` comparison via `PartialEq` | `assert_eq!(person.name, "Alice")` |
| Move vs Copy semantics | `Point` is `Copy` so passing it doesn't consume it |
| Nested pattern destructuring | `rect_area` — destructures Rectangle containing Points |
| `.abs()` for unsigned arithmetic | `rect_area` — area is always positive |
| `f32` to `i32` casting | `square` — `size as i32` |
| Function composition | `square_area`, `square_print` — chaining outputs |

---

## 12 tests — all passing

Tests cover: struct creation (named and tuple structs), field access (direct and nested), formatted string output for all four struct types, rectangle area calculation with nested destructuring, square construction from a corner point and size, and the composition of square + area/print functions.
