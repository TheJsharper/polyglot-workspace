# If/else tests review

These tests in [if_else_test.rs](./if_else_test.rs) check public exports and
selection of the largest or smallest number. Run them from the `01-basics`
directory:

```powershell
cargo test --package basics --test if_else_test
```

| Test | What it verifies |
| --- | --- |
| `test_control_flow_exports` | Both modules are publicly accessible: the if/else max and min of `5, 10` are `10` and `5`, and the loop max and min for `5` are `5` and `1`. The parent module also exposes `get_big_number(5, 10) = 10` and `get_sum(5) = 15`. |
| `test_if_else` | With the smaller number first, max returns `10` and min returns `5`. |
| `test_if_else_reverse` | With the larger number first, max still returns `10` and min returns `5`. |
| `test_if_else_equal` | When both inputs are `5`, max and min both return `5`. |
| `test_get_biggest_of_three` | The largest value, `10`, is returned when placed first, second, or third. |
| `test_get_smallest_of_three` | The smallest value, `5`, is returned when placed first or second; the second-position case is repeated with the other values swapped. |
| `test_get_biggest_of_four` | The largest value, `10`, is returned when placed in each of the four positions. |
| `test_get_smallest_of_four` | Each input contains `3` as the fourth value, and each returns `3`; the other three values are rearranged. |

These tests do not cover every tie or every position of the smallest value.
