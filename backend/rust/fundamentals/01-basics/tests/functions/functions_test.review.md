# Functions tests review

The function examples are fully exercised at the line and region level by
[functions_test.rs](./functions_test.rs). The 17 focused tests pass and verify
the public behavior through `basics::functions`.

## Quick path

From `01-basics`, run:

```powershell
cargo test --package basics --test functions_test -- --nocapture
```

For focused coverage:

```powershell
cargo llvm-cov --package basics --test functions_test --summary-only
```

The focused coverage run reports **100% line, region, and function coverage**
for `src/functions/functions.rs`.

## Test-case coverage

| Test group | Cases verified |
| --- | --- |
| `test_is_divisible_by` | A divisible pair and a non-divisible pair. |
| `test_is_divisible_by_zero` | Division by zero safely returns `false`. |
| `test_is_even` / `test_is_even_zero` | Positive even and odd values, including zero as even. |
| `test_is_odd` / `test_is_odd_zero` | Positive odd and even values, including zero as not odd. |
| `test_is_positive` / `test_is_positive_zero` | Positive, negative, and zero boundaries. |
| `test_is_negative` / `test_is_negative_zero` | Negative, positive, and zero boundaries. |
| `test_is_zero` / `test_is_zero_zero` | Zero and nonzero values. |
| `test_fibonacci` | Base cases `0` and `1`, plus the recursive case `5`. |
| `test_factorial` | Base cases `0` and `1`, plus the recursive case `5`. |
| `test_square` | Positive and negative inputs. |
| `test_fizz_buzz` | Divisible by 3, 5, both 3 and 5, and neither. |
| `test_fizz_buzz_to` | Ordered generation from `1` through `5`, including number and word substitutions. |

## Coverage limits

Line coverage is complete, but it does not prove every input domain is safe or
intentional:

- Divisibility is not tested with a negative dividend or negative divisor.
- Even and odd checks are not tested with negative values.
- `fizz_buzz` is not tested at zero or with negative values.
- `fizz_buzz_to` is not tested for zero or a negative upper bound; both
  currently produce an empty vector.
- Recursive `fibonacci` and `factorial` are checked only at small values.
  Larger inputs can be slow or overflow `u32`; the public contract does not
  specify a maximum or error strategy.
- `square` is not tested near `i32` overflow boundaries.

## Verification checklist

- [x] The focused target compiles without warnings.
- [x] All 17 tests pass.
- [x] Every function in `src/functions/functions.rs` is covered.
- [ ] Boundary behavior for recursive overflow and signed negative inputs is
      documented or tested when the examples become production-oriented.
