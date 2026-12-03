# For-loop test cases

[for_loops_test.rs](./for_loops_test.rs) covers each public function in the
for-loop module. From the `01-basics` directory, run:

```powershell
cargo test --package basics --test for_loops_test
```

## Iteration and aggregation

| Test | Cases checked |
| --- | --- |
| `test_example_for_loop` | Exclusive ranges return the next value after the final iteration, including negative values and a range ending at `i32::MAX`. Equal or reversed bounds return the starting value. |
| `test_get_sum_from_array_for_loop` | Positive and mixed-sign arrays, a singleton, and an empty array produce the expected sums. |
| `test_get_product_from_array_for_loop` | A negative product, a zero element, a singleton, and an empty array produce `-24`, `0`, `7`, and `1`. |
| `test_get_average_from_array_for_loop` | Mixed, fractional, and single-element averages are `2.0`, `1.5`, and `7.0`; an empty array returns `NaN`. |
| `test_get_count_from_array_for_loop` | A five-element array returns `5`; an empty array returns `0`. |
| `test_get_even_count_from_array_for_loop` | Counts even values, including negative numbers and zero; all-odd and empty inputs return `0`. |
| `test_get_odd_count_from_array_for_loop` | Counts odd values, including negative numbers; all-even and empty inputs return `0`. |
| `test_get_min_from_array_for_loop` | Finds the minimum in positive, negative, repeated-minimum, and singleton inputs; an empty input returns `None`. |
| `test_get_max_from_array_for_loop` | Finds the maximum in positive, negative, repeated-maximum, and singleton inputs; an empty input returns `None`. |
| `test_get_sum_from_to` | Inclusive normal, singleton, mixed-sign, and reversed ranges produce `15`, `3`, `0`, and `0`. |
| `test_get_product_from_to` | Inclusive normal, singleton, zero-containing, negative, and reversed ranges produce `120`, `3`, `0`, `6`, and `1`. |
| `test_get_reverse_from_to` | Reverses normal, singleton, and mixed-sign inclusive ranges; a reversed input range produces an empty vector. |
| `test_iterate_array_for_loop` | Copies normal, mixed-sign/repeated, and empty arrays in order. |
| `test_iterate_vec_for_loop` | Copies normal, mixed-sign/repeated, and empty vectors in order without consuming the original. |

## Searches and name examples

| Test | Cases checked |
| --- | --- |
| `test_find_in_array_for_loop` | Finds first, middle, and last elements; returns false for missing and empty inputs. |
| `test_find_index_in_array_for_loop` | Finds first, middle, and last positions; duplicates return the first index, and missing or empty inputs return `None`. |
| `test_find_last_index_in_array_for_loop` | Finds the last occurrence of a duplicate and a unique first-position element; missing or empty inputs return `None`. |
| `test_find_in_vec_for_loop` | Finds first, middle, and last vector elements; returns false for missing and empty inputs. |
| `test_find_index_in_vec_for_loop` | Finds first, middle, and last positions; duplicates return the first index, and missing or empty inputs return `None`. |
| `test_find_name_in_vec_for_loop_return_str` | Finds names, returns `None` for missing and empty inputs, and verifies that the returned reference points to the original first matching string, including duplicates. |
| `test_name_examples_output` | Runs the borrowed, consuming, and mutable name examples in a child test process and checks every output line in order, including Ferris's special greeting and the final mutated vector. |

The range and arithmetic tests use small values except for the single-step
boundary case; arithmetic overflow behavior is not covered.
