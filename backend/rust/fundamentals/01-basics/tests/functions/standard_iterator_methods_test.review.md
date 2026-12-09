# Standard Iterator method demos review

This lesson provides a concrete `i32`, `f64`, or string example for every
method listed by Rust's `Iterator` trait. Public helpers avoid generic
signatures so the demonstrated input and output types remain easy to read.

## Quick path

```powershell
cargo test --package basics --test standard_iterator_methods_test
cargo test --package basics --test run_all
cargo llvm-cov --package basics --test standard_iterator_methods_test --summary-only
```

The stable examples are compiled and covered on the repository's stable Rust
toolchain. Fifteen API methods remain nightly-only in Rust 1.99; their concrete
examples are retained behind the `nightly-iterator-methods` feature.

## Starting and moving through iteration

| Method | Concrete demo | Expected idea |
| --- | --- | --- |
| `next` | `next_example` | Returns the first value and leaves a remaining count. |
| `next_chunk`¹ | `next_chunk_example` | Returns `[1, 2]` or reports the remaining length. |
| `size_hint` | `size_hint_example` | A slice iterator reports lower and upper sizes of `3`. |
| `count` | `count_example` | Consumes the iterator and returns its length. |
| `last` | `last_example` | Returns the final item. |
| `advance_by`¹ | `advance_by_example` | Advances by a count and returns the next item. |
| `nth` | `nth_example` | Returns the zero-based item. |
| `step_by` | `step_by_example` | Keeps every second input item. |

## Combining iterators

| Method | Concrete demo | Behavior |
| --- | --- | --- |
| `chain` | `chain_example` | Concatenates two integer slices. |
| `zip` | `zip_example` | Pairs values and stops at the shorter input. |
| `intersperse`¹ | `intersperse_example` | Inserts one fixed separator between values. |
| `intersperse_with`¹ | `intersperse_with_example` | Generates each separator value. |
| `unzip` | `unzip_example` | Splits `(i32, String)` pairs into two vectors. |

## Mapping, filtering, and inspection

| Method | Concrete demo | Behavior |
| --- | --- | --- |
| `map` | `map_example` | Doubles every value. |
| `for_each` | `for_each_example` | Accumulates values as a side effect. |
| `filter` | `filter_example` | Keeps even values. |
| `filter_map` | `filter_map_example` | Parses strings and drops failed parses. |
| `enumerate` | `enumerate_example` | Adds zero-based indices. |
| `peekable` | `peekable_example` | Peeks without consuming, then consumes. |
| `map_while` | `map_while_example` | Transforms until a negative value ends the stream. |
| `inspect` | `inspect_example` | Records values while collecting unchanged values. |
| `by_ref` | `by_ref_example` | Consumes a prefix while retaining the iterator for later. |

## Bounded and conditional iteration

| Method | Concrete demo | Behavior |
| --- | --- | --- |
| `skip_while` | `skip_while_example` | Skips the leading negative sequence. |
| `take_while` | `take_while_example` | Takes values below `5`. |
| `skip` | `skip_example` | Drops a fixed number of values. |
| `take` | `take_example` | Retains a fixed maximum number of values. |
| `scan` | `scan_example` | Emits running totals while maintaining state. |
| `cycle` | `cycle_example` | Repeats a sequence twice. |
| `fuse` | `fuse_example` | Presents the iterator with fused-termination semantics. |

## Flattening and chunking

| Method | Concrete demo | Behavior |
| --- | --- | --- |
| `flat_map` | `flat_map_example` | Replaces each number with `[n, n * 10]` and flattens. |
| `flatten` | `flatten_example` | Flattens nested vectors. |
| `map_windows`¹ | `map_windows_example` | Maps each pair to its sum. |
| `array_chunks`¹ | `array_chunks_example` | Produces arrays containing two values. |

## Collecting and partitioning

| Method | Concrete demo | Behavior |
| --- | --- | --- |
| `collect` | `collect_example` | Converts integers to `Vec<String>`. |
| `try_collect`¹ | `try_collect_example` | Collects parsed integers or returns an error. |
| `collect_into`¹ | `collect_into_example` | Extends an existing vector with doubled values. |
| `partition` | `partition_example` | Splits even and odd values into two vectors. |
| `partition_in_place`¹ | `partition_in_place_example` | Reorders a mutable slice and returns the partition index. |
| `is_partitioned`¹ | `is_partitioned_example` | Checks whether matching values precede non-matches. |

## Folding and fallible work

| Method | Concrete demo | Success result |
| --- | --- | --- |
| `try_fold` | `try_fold_example` | Sums nonnegative integers or returns an error. |
| `try_for_each` | `try_for_each_example` | Accumulates with a fallible callback. |
| `fold` | `fold_example` | Sums with an initial accumulator. |
| `reduce` | `reduce_example` | Adds values without a separate initial value. |
| `try_reduce`¹ | `try_reduce_example` | Uses checked addition and reports overflow. |
| `sum` | `sum_example` | Standard integer sum. |
| `product` | `product_example` | Standard integer product. |

## Predicates and search

| Method | Concrete demo | Behavior |
| --- | --- | --- |
| `all` | `all_example` | Checks that every value is positive. |
| `any` | `any_example` | Checks whether any value is zero. |
| `find` | `find_first_even` | Returns the first even reference. |
| `find_map` | `parse_first_positive` | Returns the first parsed positive integer. |
| `try_find`¹ | `try_find_example` | Searches while allowing the predicate to fail. |
| `position` | `find_first_even_position` | Returns the first even index. |
| `rposition` | `rposition_example` | Returns the last matching index. |
| custom short-circuit | `find_first_match_with_visits` | Proves that `find` stops at the first match. |

## Extrema

| Method | Concrete demo | Behavior |
| --- | --- | --- |
| `max` | `max_example` | Largest integer. |
| `min` | `min_example` | Smallest integer. |
| `max_by_key` | `max_by_key_example` | Longest string. |
| `max_by` | `max_by_example` | Integer with greatest absolute value. |
| `min_by_key` | `min_by_key_example` | Shortest string. |
| `min_by` | `min_by_example` | Integer with smallest absolute value. |

For ties, the standard method's documented tie behavior applies; the tests use
inputs without ambiguous numeric ties.

## Direction and borrowed-item adapters

| Method | Concrete demo | Behavior |
| --- | --- | --- |
| `rev` | `rev_example` | Reverses a double-ended iterator. |
| `copied` | `copied_example` | Converts `&i32` items to owned `i32`. |
| `cloned` | `cloned_example` | Clones `&String` items to owned strings. |

## Lexicographic comparison

| Method | Concrete demo | Behavior |
| --- | --- | --- |
| `cmp` | `cmp_example` | Lexicographic integer ordering. |
| `cmp_by`¹ | `cmp_by_example` | Compares absolute integer values. |
| `partial_cmp` | `partial_cmp_example` | Float ordering represented as `Option<Ordering>`. |
| `partial_cmp_by`¹ | `partial_cmp_by_example` | Compares absolute float values and preserves `None` for NaN. |
| `eq` | `eq_example` | Exact iterator equality. |
| `eq_by`¹ | `eq_by_example` | Equality by absolute value. |
| `ne` | `ne_example` | Exact inequality. |
| `lt` | `lt_example` | Lexicographically less than. |
| `le` | `le_example` | Lexicographically less than or equal. |
| `gt` | `gt_example` | Lexicographically greater than. |
| `ge` | `ge_example` | Lexicographically greater than or equal. |

## Sortedness

| Method | Concrete demo | Behavior |
| --- | --- | --- |
| `is_sorted` | `is_sorted_example` | Checks natural integer ordering. |
| `is_sorted_by` | `is_sorted_by_example` | Checks ordering by absolute value. |
| `is_sorted_by_key` | `is_sorted_by_key_example` | Checks words by length. |

## Test coverage

The focused test target groups methods by behavior:

- `test_positioning_methods`: `next`, `size_hint`, `count`, `last`, `nth`,
  `step_by`.
- `test_combining_methods`: `chain`, `zip`, `enumerate`, `unzip`.
- `test_mapping_filtering_and_side_effect_methods`: `map`, `for_each`,
  `filter`, `filter_map`, `inspect`.
- `test_bounded_iteration_methods`: `peekable`, `skip_while`, `take_while`,
  `map_while`, `skip`, `take`.
- `test_stateful_adapter_methods`: `scan`, `flat_map`, `flatten`, `fuse`,
  `by_ref`.
- `test_collect_and_partition_methods`: `collect`, `partition`.
- `test_fold_reduce_and_predicate_methods`: fallible consumers, `fold`,
  `reduce`, `all`, `any`.
- `test_search_and_extrema_methods`: `rposition` and all six extrema methods.
- `test_copy_repeat_and_numeric_consumers`: `rev`, `copied`, `cloned`,
  `cycle`, `sum`, `product`.
- `test_comparison_methods`: all stable lexicographic comparisons.
- `test_sorted_methods`: all three sortedness methods.
- Existing focused tests cover `find`, `rfind`, `find_map`, and short
  circuiting.

## Nightly-only methods

Methods marked `¹` are still behind unstable standard-library features. Their
examples are concrete and retained behind:

```toml
nightly-iterator-methods = []
```

They require nightly Rust and enabling the feature. The stable test run
intentionally compiles and verifies every stable method; the feature-gated
test verifies the nightly methods when that toolchain is available.

## Verification checklist

- [x] Stable source builds without warnings.
- [x] Focused stable tests pass.
- [x] Every stable `Iterator` method has a concrete helper and assertion.
- [x] Every nightly-only method has a feature-gated helper and assertion.
- [x] Public examples use concrete numbers, strings, slices, and vectors
      rather than generic function parameters.
- [ ] Run nightly-only tests when a nightly toolchain is selected and the
      Cargo feature is enabled.
