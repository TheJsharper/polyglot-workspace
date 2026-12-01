# Enums — Review

## What is an enum?

An enum (enumeration) defines a type that can be **one of several variants**. Each variant is a distinct value. Unlike C enums, Rust variants can carry data.

```rust
enum Direction {
    Up,
    Down,
    Left,
    Right,
}
```

### Three kinds of enum variants

| Kind | Example | Carries data? |
|------|---------|---------------|
| Unit variant | `Color::Red` | No |
| Tuple variant | `WebEvent::KeyPress(char)` | Yes — positional |
| Struct variant | `WebEvent::Click { x: i32, y: i32 }` | Yes — named fields |

### Pattern matching with `match`

Every `match` must be **exhaustive** — all variants must be covered, or a `_` wildcard must be present. This is compile-time enforced.

```rust
match color {
    Color::Red => "Red".to_string(),
    Color::Green => "Green".to_string(),
    Color::Blue => "Blue".to_string(),
}
```

---

## Module structure

```
src/enums/
  mod.rs         → re-exports: `mod enums; pub use enums::*;`
  enums.rs       → all enums and functions
```

---

## Enum-by-enum breakdown

### Color

```rust
pub enum Color {
    Red,
    Green,
    Blue,
}
```

Three unit variants. No associated data. The simplest kind of enum.

### Direction

```rust
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}
```

Four unit variants. Same pattern as `Color` — just named constants with type safety.

### WebEvent

```rust
pub enum WebEvent {
    PageLoad,
    PageUnload,
    Click { x: i32, y: i32 },
    KeyPress(char),
    Load,
    Resize,
}
```

A **mixed enum** — some variants carry data, some don't:

| Variant | Kind | Data |
|---------|------|------|
| `PageLoad` | Unit | None |
| `PageUnload` | Unit | None |
| `Click` | Struct | `x: i32, y: i32` |
| `KeyPress` | Tuple | `char` |
| `Load` | Unit | None |
| `Resize` | Unit | None |

---

## Test-by-test breakdown

### test_print_color

```rust
assert_eq!(print_color(&Color::Red), "Red");
assert_eq!(print_color(&Color::Green), "Green");
assert_eq!(print_color(&Color::Blue), "Blue");
```

Tests all three `Color` variants. The function takes `&Color` (a borrow) and returns a `String` via `match`.

### test_print_direction

```rust
assert_eq!(print_direction(&Direction::Up), "Up");
assert_eq!(print_direction(&Direction::Down), "Down");
assert_eq!(print_direction(&Direction::Left), "Left");
assert_eq!(print_direction(&Direction::Right), "Right");
```

Tests all four `Direction` variants. Same pattern as `Color`.

### test_print_web_event

```rust
assert_eq!(print_web_event(&WebEvent::PageLoad), "PageLoad");
assert_eq!(print_web_event(&WebEvent::PageUnload), "PageUnload");
assert_eq!(print_web_event(&WebEvent::Click{x: 10, y: 20}), "Click at (10, 20)");
assert_eq!(print_web_event(&WebEvent::KeyPress('a')), "KeyPress(a)");
assert_eq!(print_web_event(&WebEvent::Load), "Load");
assert_eq!(print_web_event(&WebEvent::Resize), "Resize");
```

The comprehensive test — all six variants in one function. Demonstrates:
- **Unit variants**: `PageLoad`, `PageUnload`, `Load`, `Resize` — matched directly
- **Struct variant**: `Click { x, y }` — destructured with named fields, formatted into `"Click at (10, 20)"`
- **Tuple variant**: `KeyPress(c)` — destructured with a single positional value, formatted into `"KeyPress(a)"`

### test_print_web_event_page_unload / page_load / load / resize

Single-variant tests. Each isolates one unit variant for focused coverage.

### test_print_web_event_click

```rust
assert_eq!(print_web_event(&WebEvent::Click{x: 10, y: 20}), "Click at (10, 20)");
```

Tests the struct variant with coordinates (10, 20).

### test_print_web_event_click_with_different_coordinates

```rust
assert_eq!(print_web_event(&WebEvent::Click{x: 5, y: 15}), "Click at (5, 15)");
```

Same struct variant, different coordinates — confirms the formatting works with any values, not just hardcoded ones.

### test_print_web_event_key_press

```rust
assert_eq!(print_web_event(&WebEvent::KeyPress('a')), "KeyPress(a)");
```

Tests the tuple variant with character `'a'`.

### test_print_web_event_key_press_with_different_character

```rust
assert_eq!(print_web_event(&WebEvent::KeyPress('b')), "KeyPress(b)");
```

Same tuple variant, different character — confirms the pattern works generically.

---

## Rust concepts demonstrated

| Concept | Where |
|---------|-------|
| Unit enum variants | `Color`, `Direction`, `WebEvent::PageLoad` etc. |
| Tuple enum variant | `WebEvent::KeyPress(char)` |
| Struct enum variant | `WebEvent::Click { x: i32, y: i32 }` |
| `match` exhaustiveness | All `print_*` functions — every variant covered |
| Pattern destructuring in match | `Click { x, y }` extracts named fields |
| Tuple destructuring in match | `KeyPress(c)` extracts positional value |
| Borrowed enum parameter `&T` | All `print_*` functions take `&Enum` |
| `format!` with extracted values | `Click`, `KeyPress` formatting |
| Enum as domain modeling | `WebEvent` models browser events with data |

---

## 11 tests — all passing

Tests cover: unit variant matching (Color, Direction), comprehensive mixed-enum matching (WebEvent with all six variants), and isolated single-variant tests with varied data (different coordinates, different characters).
