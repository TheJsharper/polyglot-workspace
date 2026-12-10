pub fn find_first_even(values: &[i32]) -> Option<&i32> {
    values.iter().find(|&&value| value % 2 == 0)
}

pub fn find_last_even(values: &[i32]) -> Option<&i32> {
    values.iter().rfind(|&&value| value % 2 == 0)
}

pub fn find_first_even_position(values: &[i32]) -> Option<usize> {
    values.iter().position(|&value| value % 2 == 0)
}

pub fn parse_first_positive(values: &[&str]) -> Option<i32> {
    values.iter().find_map(|value| {
        value
            .parse::<i32>()
            .ok()
            .filter(|parsed| parsed.is_positive())
    })
}

pub fn find_first_match_with_visits(values: &[i32], target: i32) -> (Option<&i32>, usize) {
    let mut visited = 0;
    let found = values.iter().find(|&&value| {
        visited += 1;
        value == target
    });
    (found, visited)
}

pub fn next_example(values: &[i32]) -> (Option<i32>, usize) {
    let mut iter = values.iter().copied();
    (iter.next(), iter.count())
}

#[cfg(feature = "nightly-iterator-methods")]
pub fn next_chunk_example(values: &[i32]) -> Result<[i32; 2], usize> {
    let mut iter = values.iter().copied();
    iter.next_chunk::<2>().map_err(|remaining| remaining.len())
}

pub fn size_hint_example(values: &[i32]) -> (usize, Option<usize>) {
    values.iter().size_hint()
}

pub fn count_example(values: &[i32]) -> usize {
    values.iter().count()
}

pub fn last_example(values: &[i32]) -> Option<i32> {
    values.iter().copied().last()
}

#[cfg(feature = "nightly-iterator-methods")]
pub fn advance_by_example(values: &[i32], count: usize) -> (bool, Option<i32>) {
    let mut iter = values.iter().copied();
    let advanced = iter.advance_by(count).is_ok();
    (advanced, iter.next())
}

pub fn nth_example(values: &[i32], index: usize) -> Option<i32> {
    values.iter().copied().nth(index)
}

pub fn step_by_example(values: &[i32], step: usize) -> Vec<i32> {
    values.iter().copied().step_by(step).collect()
}

pub fn chain_example(left: &[i32], right: &[i32]) -> Vec<i32> {
    left.iter().chain(right).copied().collect()
}

pub fn zip_example(left: &[i32], right: &[i32]) -> Vec<(i32, i32)> {
    left.iter().copied().zip(right.iter().copied()).collect()
}

#[cfg(feature = "nightly-iterator-methods")]
pub fn intersperse_example(values: &[i32], separator: i32) -> Vec<i32> {
    values.iter().copied().intersperse(separator).collect()
}

#[cfg(feature = "nightly-iterator-methods")]
pub fn intersperse_with_example(values: &[i32]) -> Vec<i32> {
    values.iter().copied().intersperse_with(|| -1).collect()
}

pub fn map_example(values: &[i32]) -> Vec<i32> {
    values.iter().map(|value| value * 2).collect()
}

pub fn for_each_example(values: &[i32]) -> i32 {
    let mut total = 0;
    values.iter().for_each(|value| total += value);
    total
}

pub fn filter_example(values: &[i32]) -> Vec<i32> {
    values
        .iter()
        .copied()
        .filter(|value| value % 2 == 0)
        .collect()
}

pub fn filter_map_example(values: &[&str]) -> Vec<i32> {
    values
        .iter()
        .filter_map(|value| value.parse().ok())
        .collect()
}

pub fn enumerate_example(values: &[&str]) -> Vec<(usize, String)> {
    values
        .iter()
        .enumerate()
        .map(|(index, value)| (index, (*value).to_owned()))
        .collect()
}

pub fn peekable_example(values: &[i32]) -> (Option<i32>, Option<i32>, Option<i32>) {
    let mut iter = values.iter().copied().peekable();
    let first_peek = iter.peek().copied();
    let first = iter.next();
    let second = iter.next();
    (first_peek, first, second)
}

pub fn skip_while_example(values: &[i32]) -> Vec<i32> {
    values
        .iter()
        .copied()
        .skip_while(|value| *value < 0)
        .collect()
}

pub fn take_while_example(values: &[i32]) -> Vec<i32> {
    values
        .iter()
        .copied()
        .take_while(|value| *value < 5)
        .collect()
}

pub fn map_while_example(values: &[i32]) -> Vec<i32> {
    values
        .iter()
        .copied()
        .map_while(|value| (value >= 0).then_some(value * 10))
        .collect()
}

pub fn skip_example(values: &[i32], count: usize) -> Vec<i32> {
    values.iter().copied().skip(count).collect()
}

pub fn take_example(values: &[i32], count: usize) -> Vec<i32> {
    values.iter().copied().take(count).collect()
}

pub fn scan_example(values: &[i32]) -> Vec<i32> {
    values
        .iter()
        .copied()
        .scan(0, |total, value| {
            *total += value;
            Some(*total)
        })
        .collect()
}

pub fn flat_map_example(values: &[i32]) -> Vec<i32> {
    values
        .iter()
        .copied()
        .flat_map(|value| [value, value * 10])
        .collect()
}

pub fn flatten_example(groups: &[Vec<i32>]) -> Vec<i32> {
    groups.iter().flatten().copied().collect()
}

#[cfg(feature = "nightly-iterator-methods")]
pub fn map_windows_example(values: &[i32]) -> Vec<i32> {
    values
        .iter()
        .copied()
        .map_windows::<_, i32, 2>(|window| window[0] + window[1])
        .collect()
}

pub fn fuse_example(values: &[i32]) -> Vec<i32> {
    values.iter().copied().fuse().collect()
}

pub fn inspect_example(values: &[i32]) -> (Vec<i32>, Vec<i32>) {
    let mut visited = Vec::new();
    let result = values
        .iter()
        .copied()
        .inspect(|value| visited.push(*value))
        .collect();
    (result, visited)
}

pub fn by_ref_example(values: &[i32]) -> (Vec<i32>, Option<i32>) {
    let mut iter = values.iter().copied();
    let first_two = iter.by_ref().take(2).collect();
    (first_two, iter.next())
}

pub fn collect_example(values: &[i32]) -> Vec<String> {
    values.iter().map(ToString::to_string).collect()
}

#[cfg(feature = "nightly-iterator-methods")]
pub fn try_collect_example(values: &[&str]) -> Result<Vec<i32>, &'static str> {
    values
        .iter()
        .map(|value| value.parse::<i32>().map_err(|_| "invalid integer"))
        .try_collect()
}

#[cfg(feature = "nightly-iterator-methods")]
pub fn collect_into_example(values: &[i32], target: &mut Vec<i32>) -> Vec<i32> {
    values
        .iter()
        .copied()
        .map(|value| value * 2)
        .collect_into(target);
    target.clone()
}

pub fn partition_example(values: &[i32]) -> (Vec<i32>, Vec<i32>) {
    values.iter().copied().partition(|value| value % 2 == 0)
}

#[cfg(feature = "nightly-iterator-methods")]
pub fn partition_in_place_example(values: &mut [i32]) -> usize {
    values.iter_mut().partition_in_place(|value| value % 2 == 0)
}

#[cfg(feature = "nightly-iterator-methods")]
pub fn is_partitioned_example(values: &[i32]) -> bool {
    values
        .iter()
        .copied()
        .is_partitioned(|value| value % 2 == 0)
}

pub fn try_fold_example(values: &[i32]) -> Result<i32, &'static str> {
    values.iter().try_fold(0, |total, value| {
        if *value < 0 {
            Err("negative value")
        } else {
            Ok(total + value)
        }
    })
}

pub fn try_for_each_example(values: &[i32]) -> Result<i32, &'static str> {
    let mut total = 0;
    values
        .iter()
        .try_for_each(|value| {
            if *value < 0 {
                Err("negative value")
            } else {
                total += value;
                Ok(())
            }
        })
        .map(|_| total)
}

pub fn fold_example(values: &[i32]) -> i32 {
    values.iter().fold(0, |total, value| total + value)
}

pub fn reduce_example(values: &[i32]) -> Option<i32> {
    values.iter().copied().reduce(i32::saturating_add)
}

#[cfg(feature = "nightly-iterator-methods")]
pub fn try_reduce_example(values: &[i32]) -> Result<Option<i32>, &'static str> {
    values
        .iter()
        .copied()
        .try_reduce(|left, right| left.checked_add(right).ok_or("integer overflow"))
}

pub fn all_example(values: &[i32]) -> bool {
    values.iter().all(|value| *value > 0)
}

pub fn any_example(values: &[i32]) -> bool {
    values.iter().any(|value| *value == 0)
}

#[cfg(feature = "nightly-iterator-methods")]
pub fn try_find_example(values: &[i32], target: i32) -> Result<Option<&i32>, &'static str> {
    values.iter().try_find(|&&value| {
        if value < 0 {
            Err("negative value")
        } else {
            Ok(value == target)
        }
    })
}

pub fn rposition_example(values: &[i32], target: i32) -> Option<usize> {
    values.iter().rposition(|&value| value == target)
}

pub fn max_example(values: &[i32]) -> Option<i32> {
    values.iter().copied().max()
}

pub fn min_example(values: &[i32]) -> Option<i32> {
    values.iter().copied().min()
}

pub fn max_by_key_example(words: &[&str]) -> Option<String> {
    words
        .iter()
        .max_by_key(|word| word.len())
        .map(ToString::to_string)
}

pub fn max_by_example(values: &[i32]) -> Option<i32> {
    values
        .iter()
        .copied()
        .max_by(|left, right| left.abs().cmp(&right.abs()))
}

pub fn min_by_key_example(words: &[&str]) -> Option<String> {
    words
        .iter()
        .min_by_key(|word| word.len())
        .map(ToString::to_string)
}

pub fn min_by_example(values: &[i32]) -> Option<i32> {
    values
        .iter()
        .copied()
        .min_by(|left, right| left.abs().cmp(&right.abs()))
}

pub fn rev_example(values: &[i32]) -> Vec<i32> {
    values.iter().copied().rev().collect()
}

pub fn unzip_example(values: &[(i32, String)]) -> (Vec<i32>, Vec<String>) {
    values.iter().cloned().unzip()
}

pub fn copied_example(values: &[i32]) -> Vec<i32> {
    values.iter().copied().collect()
}

pub fn cloned_example(values: &[String]) -> Vec<String> {
    values.iter().cloned().collect()
}

pub fn cycle_example(values: &[i32]) -> Vec<i32> {
    values
        .iter()
        .copied()
        .cycle()
        .take(values.len() * 2)
        .collect()
}

#[cfg(feature = "nightly-iterator-methods")]
pub fn array_chunks_example(values: &[i32]) -> Vec<[i32; 2]> {
    values.iter().copied().array_chunks::<2>().collect()
}

pub fn sum_example(values: &[i32]) -> i32 {
    values.iter().copied().sum()
}

pub fn product_example(values: &[i32]) -> i32 {
    values.iter().copied().product()
}

pub fn cmp_example(left: &[i32], right: &[i32]) -> std::cmp::Ordering {
    left.iter().cmp(right)
}

#[cfg(feature = "nightly-iterator-methods")]
pub fn cmp_by_example(left: &[i32], right: &[i32]) -> std::cmp::Ordering {
    left.iter()
        .cmp_by(right, |left, right| left.abs().cmp(&right.abs()))
}

pub fn partial_cmp_example(left: &[f64], right: &[f64]) -> Option<std::cmp::Ordering> {
    left.iter().partial_cmp(right)
}

#[cfg(feature = "nightly-iterator-methods")]
pub fn partial_cmp_by_example(left: &[f64], right: &[f64]) -> Option<std::cmp::Ordering> {
    left.iter()
        .partial_cmp_by(right, |left, right| left.abs().partial_cmp(&right.abs()))
}

pub fn eq_example(left: &[i32], right: &[i32]) -> bool {
    left.iter().eq(right)
}

#[cfg(feature = "nightly-iterator-methods")]
pub fn eq_by_example(left: &[i32], right: &[i32]) -> bool {
    left.iter()
        .eq_by(right, |left, right| left.abs() == right.abs())
}

pub fn ne_example(left: &[i32], right: &[i32]) -> bool {
    left.iter().ne(right)
}

pub fn lt_example(left: &[i32], right: &[i32]) -> bool {
    left.iter().lt(right)
}

pub fn le_example(left: &[i32], right: &[i32]) -> bool {
    left.iter().le(right)
}

pub fn gt_example(left: &[i32], right: &[i32]) -> bool {
    left.iter().gt(right)
}

pub fn ge_example(left: &[i32], right: &[i32]) -> bool {
    left.iter().ge(right)
}

pub fn is_sorted_example(values: &[i32]) -> bool {
    values.iter().is_sorted()
}

pub fn is_sorted_by_example(values: &[i32]) -> bool {
    values
        .iter()
        .is_sorted_by(|left, right| left.abs() <= right.abs())
}

pub fn is_sorted_by_key_example(words: &[&str]) -> bool {
    words.iter().is_sorted_by_key(|word| word.len())
}
