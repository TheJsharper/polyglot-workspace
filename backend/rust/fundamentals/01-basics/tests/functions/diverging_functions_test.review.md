# Diverging function tests review

The diverging-function examples demonstrate why the never type, `!`, is useful
when a branch cannot produce a value.

## Quick path

From `01-basics`, run:

```powershell
cargo test --package basics --test diverging_functions_test
cargo test --package basics --test run_all
```

## Test-case coverage

| Test | Case verified |
| --- | --- |
| `test_diverging_function` | The first wrapper propagates a specific panic. |
| `test_another_diverging_function` | The second wrapper propagates a distinct panic. |
| `test_foo` | The third wrapper preserves the never-returning behavior. |
| `test_require_positive_returns_positive_value` | Valid input is returned unchanged. |
| `test_require_positive_panics_for_zero` | Fail-fast validation rejects zero. |
| `test_require_positive_panics_for_negative_value` | Fail-fast validation rejects negative input. |
| `test_unwrap_required_returns_present_value` | `Some(T)` yields `T` from the match. |
| `test_unwrap_required_panics_for_missing_value` | `None` takes a `!` branch that coerces to `T`. |

## Concepts demonstrated

`require_positive` uses a diverging helper for invalid state. Because
`fail_with_message` never returns, execution continues after the guard only
when the value is valid.

`unwrap_required` uses `fail_with_message` inside a `match` whose other arm
returns `T`. The `!` result can coerce to `T`, so callers receive a convenient
non-optional value while missing data fails immediately.

## Verification checklist

- [x] Every existing diverging wrapper is tested.
- [x] Both successful and panic paths are covered.
- [x] Expected panic messages prevent unrelated failures from passing.
- [x] The focused test target is included in `run_all.rs`.
