# Methods tests review

The methods examples exercise ownership, borrowing, mutation, associated
functions, and automatic destruction through integration tests.

## Quick path

From `01-basics`, run:

```powershell
cargo test --package basics --test methods_test -- --nocapture
cargo llvm-cov --package basics --test methods_test --summary-only
```

## Test-case coverage

| Test group | Cases verified |
| --- | --- |
| `test_create_point` | Associated construction and public point coordinates. |
| `test_create_rectangle` | Rectangle construction, area, and perimeter. |
| `test_rectangle_measurements_are_absolute` | Point order does not change area or perimeter. |
| `test_create_rectangle_origin` | Both corners use the zero origin. |
| `test_create_rectangle_with_points` | Two caller-provided points are retained. |
| `test_create_rectangle_square` | Square corner coordinates use the requested size. |
| `test_create_rectangle_from_origin` | First corner defaults to the origin. |
| `test_create_rectangle_translated` | Mutable `&mut self` translation updates both points. |
| `test_create_rectangle_scaled` | Mutable scaling updates both coordinates of both points. |
| `test_create_pair` | Two owned points are returned in order. |
| `test_create_pair_from_origin` | Pair construction supplies an origin point. |
| `test_create_pair_boxed` | Points are heap-allocated in a boxed pair. |
| `test_create_pair_boxed_from_origin` | Boxed-pair construction supplies an origin. |
| `test_destroy_helpers` | Every explicit destruction wrapper consumes and releases its input, including boxed heap resources. |

## Coverage result

The focused coverage command reports complete line, region, and function
coverage for [methods.rs](../../src/functions/methods.rs). The destruction
helpers contain no runtime assertions beyond successful completion because
their purpose is demonstrating automatic ownership cleanup at end of scope.

## Verification checklist

- [x] All focused method tests pass.
- [x] Every public creation and destruction helper is called.
- [x] `methods.rs` has complete focused line and function coverage.
- [x] No warnings are emitted for the method test target.
