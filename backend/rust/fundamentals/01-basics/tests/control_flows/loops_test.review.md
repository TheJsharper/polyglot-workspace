# Loop tests review

The tests in [loops_test.rs](./loops_test.rs) exercise every public loop
function, including their current behavior for empty inputs. Run them from
the `01-basics` directory:

```powershell
cargo test --package basics --test loops_test
```

## Number ranges

| Test | What it verifies |
| --- | --- |
| `test_example_loop_completes` | Calls the example loop and passes if it returns without panicking; it does not inspect the internal counter. |
| `test_example_loop_returning_value` | Checks that the loop breaks with `20` when the counter reaches `10`, through both the loop module and the parent re-export. |
| `test_example_nested_labeled_loops_completes` | Calls the public nested-loop example and verifies that it returns without panicking. A unit test in `loops.rs` also checks the exact order of the three messages and confirms the labeled break exits the outer loop. |
| `test_get_max` | The maximum for `5` is `5`; `1` and `0` both return the initial value `1`. |
| `test_get_min` | The minimum for `5`, `1`, and `0` is `1`, including the current initial-value behavior for an empty range. |
| `test_get_sum` | The sum from `1` through `5` is `15`; zero and negative limits yield `0`. |
| `test_get_product` | The product through `5` is `120`; limits `1`, `0`, and `-3` yield `1`. |
| `test_get_average` | Limits `5` and `2` produce `3.0` and `1.5`; a zero limit produces `NaN`. |
| `test_get_count` | A limit of `5` counts five values; zero and negative limits count none. |
| `test_get_even_count` | Limits `5` and `6` contain two and three even values; zero and negative limits contain none. |
| `test_get_odd_count` | Limits `5` and `6` contain three odd values; zero and negative limits contain none. |

## Arrays

| Test | What it verifies |
| --- | --- |
| `test_get_max_from_array` | Finds the maximum in mixed, all-negative, and single-element arrays, including a repeated maximum. |
| `test_get_max_from_empty_array_panics` | An empty array triggers an index-out-of-bounds panic. |
| `test_get_min_from_array` | Finds the minimum in mixed, positive, and single-element arrays, including a repeated minimum. |
| `test_get_min_from_empty_array_panics` | An empty array triggers an index-out-of-bounds panic. |
| `test_get_sum_from_array` | Mixed values sum to `7`, a single value is returned, and an empty array sums to `0`. |
| `test_get_product_from_array` | A negative product is `-24`, a zero element yields `0`, a single value is returned, and an empty array yields `1`. |
| `test_get_average_from_array` | Mixed values average `2.0`, `[1, 2]` averages `1.5`, a single value averages `7.0`, and an empty array yields `NaN`. |
| `test_get_even_count_from_array` | Counts negative even values and zero as even, returns `0` for all-odd and empty arrays. |
| `test_get_odd_count_from_array` | Counts negative and positive odd values, returns `0` for all-even and empty arrays. |
| `test_get_max_from_array_loop` | The alternate max function handles mixed, all-negative, repeated-maximum, and single-element arrays. |
| `test_get_max_from_empty_array_loop_panics` | The alternate max function panics with an index-out-of-bounds message on an empty array. |
| `test_get_min_from_array_loop` | The alternate min function handles mixed, positive, repeated-minimum, and single-element arrays. |
| `test_get_min_from_empty_array_loop_panics` | The alternate min function panics with an index-out-of-bounds message on an empty array. |
| `test_get_sum_from_array_loop` | The alternate sum function returns `7` for mixed values, the single value for a one-element array, and `0` for an empty array. |
| `test_get_product_from_array_loop` | The alternate product function covers negative and zero products, a single value, and the empty-array result `1`. |

## Expected panics

The four empty-array max/min tests use `#[should_panic(expected = "index out of bounds")]`.
They pass only when the expected panic occurs. With `--nocapture`, panic messages
and backtraces may appear even though the tests pass; omit that flag to hide
output from passing tests.
