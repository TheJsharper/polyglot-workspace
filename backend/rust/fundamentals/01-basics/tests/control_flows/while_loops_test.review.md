# While-loop tests review

[while_loops_test.rs](./while_loops_test.rs) tests every public function in
the while-loop module. From `01-basics`, run:

```powershell
cargo test --package basics --test while_loops_test
```

## Loop examples and number ranges

| Test | Cases checked |
| --- | --- |
| `test_example_while_loop` | Counting until the condition is false returns `5`. |
| `test_example_while_loop_returning_value` | Multiplying the final count by four returns `20`. |
| `test_example_nested_while_loops` | The nested example returns the final outer count, `3`; it does not independently observe the inner count. |
| `test_get_sum_while_loop` | Limits `5`, `1`, `0`, and `-3` return `15`, `1`, `0`, and `0`. |
| `test_get_product_while_loop` | Limits `5`, `1`, `0`, and `-3` return `120`, `1`, `1`, and `1`; the latter two retain the initial product. |
| `test_get_average_while_loop` | Limits `5`, `2`, and `1` average `3.0`, `1.5`, and `1.0`; zero and negative limits yield `NaN`. |
| `test_get_count_while_loop` | Limits `5` and `1` count five and one values; zero and negative limits count none. |
| `test_get_even_count_while_loop` | Odd and even upper limits `5` and `6` count two and three even values; limits `1`, `0`, and `-3` count none. |
| `test_get_odd_count_while_loop` | Limits `5`, `6`, and `1` count three, three, and one odd values; zero and negative limits count none. |
| `test_get_max_while_loop` | Limits `5` and `1` return `5` and `1`; zero and negative limits return the current fallback `1`. |
| `test_get_min_while_loop` | Limits `5` and `1` return `1`; zero and negative limits also return the current fallback `1`. |

## Arrays and searches

| Test | Cases checked |
| --- | --- |
| `test_get_max_from_array_while_loop` | Positive, all-negative with a repeated maximum, and single-element arrays return their maxima; an empty array returns the current fallback `1`. |
| `test_get_min_from_array_while_loop` | Positive, mixed with a repeated minimum, and single-element arrays return their minima; an empty array returns the current fallback `1`. |
| `test_get_sum_from_array_while_loop` | Positive, mixed, single-element, and empty arrays sum to `15`, `7`, `7`, and `0`. |
| `test_get_average_from_array_while_loop` | Positive, mixed, fractional, and single-element arrays average `3.0`, `2.0`, `1.5`, and `7.0`; an empty array yields `NaN`. |
| `test_get_even_count_from_array_while_loop` | Counts negative even values and zero as even; all-odd and empty arrays return `0`. |
| `test_get_odd_count_from_array_while_loop` | Counts negative and positive odd values; all-even and empty arrays return `0`. |
| `test_find_in_array_while_loop` | Finds the first element, a repeated element, and another present element; returns false for a missing element and an empty array. |
| `test_find_index_in_array_while_loop` | Returns index `0` for the first element, index `1` for the first occurrence of a repeated element, and index `2` for another match; missing and empty cases return `None`. |
| `test_find_last_index_in_array_while_loop` | Returns index `3` for the last occurrence of a repeated element, and indices `0` and `2` for unique matches; missing and empty cases return `None`. |

The empty-array extrema result `1` is the current implementation's fallback,
not evidence that an empty array has a maximum or minimum.
