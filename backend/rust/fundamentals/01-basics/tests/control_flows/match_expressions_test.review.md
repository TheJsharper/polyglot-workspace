# Match-expression tests review

These tests verify every public match-expression example and exercise each
reachable match or `if let` branch. They return values instead of printing, so
the expected behavior can be asserted directly.

## Quick path

From `01-basics`, run:

```powershell
cargo test --package basics --test match_expressions_test
```

All test cases should pass without warnings.

To repeat the focused coverage check, install the runner once with
`cargo install cargo-llvm-cov --locked`, then run:

```powershell
cargo llvm-cov --package basics --test match_expressions_test --summary-only
```

The measured result for `match_expressions.rs` is 100% function coverage,
99.61% region coverage, and 99.47% line coverage. The single missed line is the
unreachable wildcard in `describe_guarded_u8`; every valid `u8` is either zero
or greater than zero.

## Test-case coverage

| Test group | Cases verified |
| --- | --- |
| `test_day_and_month_names` | Every valid weekday and month, plus invalid values below and above each range. |
| `test_prime_helpers` | Every mapped input for the first-prime example, fallback inputs, and true/false outcomes for prime and composite helpers. |
| `test_describe_triple_patterns` | Tuple patterns using a fixed first value, a fixed last value, a first/last pair, and the catch-all pattern. |
| `test_describe_array_patterns` | Every array-pattern arm, including ignored fields and slice binding with `@`. |
| `test_describe_color_variants` | All eight `Color` variants, including tuple payloads and the four-value variant. |
| `test_matching_references` | Explicit destructuring, dereferencing, immutable borrowing, and mutable borrowing. |
| `test_matching_structs` | All three struct-pattern arms, direct destructuring, and nested destructuring. |
| `test_matching_guards` | Both boundary and above-threshold Celsius and Fahrenheit branches. |
| `test_guarded_u8` | Zero, the first positive value, and `u8::MAX`. |
| `test_age_bindings` | Zero, special bound values, child range, teen range, and catch-all adult values. |
| `test_option_number_binding` | `42`, another `Some` value, and `None`. |
| `test_optional_number_if_let` | Successful and unsuccessful basic `if let`. |
| `test_if_let_number` | Returned `Some` on match and `None` on failure. |
| `test_if_let_with_else` | Both the match and `else` branches. |
| `test_if_let_chain` | Match, `else if`, and final `else` branches. |
| `test_if_let_enum` | Unit variant, special bound `Qux(100)`, another `Qux`, and unmatched `Baz`. |
| `test_if_let_unit_enum` | Matching `Bar` and nonmatching enum variants. |
| `test_while_let` | Starting with `None`, progressing through values, and quitting above nine immediately. |

## Important boundaries

- Temperature guards use `30C` and `86F` as the inclusive "equal or below"
  cases; the next value uses the above-threshold branch.
- Age special values `1`, `7`, `13`, and `15` intentionally precede the ranges,
  demonstrating that the alternatives arm wins when patterns overlap.
- The guarded `u8` fallback is unreachable for all valid `u8` values, so it is
  present for compiler exhaustiveness rather than a separately reachable test.

## Verification checklist

- [ ] The focused match-expression test target compiles.
- [ ] Every test case passes.
- [ ] No duplicate test function names remain.
- [ ] No unused mutable variables remain.
