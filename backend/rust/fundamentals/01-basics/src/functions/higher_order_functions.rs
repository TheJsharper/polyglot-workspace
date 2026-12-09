pub fn imperative_sum(n: i32) -> i32 {
    let mut result = 0;
    for i in 1..=n {
        result += i;
    }
    result
}

pub fn functional_sum(n: i32) -> i32 {
    (1..=n).sum()
}

pub fn find_the_sum_of_odd_squares_below_upper_limit(upper: i32) -> i32 {
    let mut acc = 0;
    for n in 0.. {
        let n_squared = n * n;

        if n_squared >= upper {
            break;
        } else if super::functions::is_odd(n_squared) {
            acc += n_squared;
        }
    }
    acc
}

pub fn functional_sum_of_odd_squares_below_upper_limit(upper: i32) -> i32 {
    (0..)
        .map(|n| n * n)
        .take_while(|&n_squared| n_squared < upper)
        .filter(|&n_squared| super::functions::is_odd(n_squared))
        .sum()
}

pub fn double_values(values: &[i32]) -> Vec<i32> {
    values.iter().map(|value| value * 2).collect()
}

pub fn keep_positive_values(values: &[i32]) -> Vec<i32> {
    values.iter().copied().filter(|value| *value > 0).collect()
}

pub fn sum_with_fold(values: &[i32]) -> i32 {
    values.iter().fold(0, |sum, value| sum + value)
}

pub fn contains_negative(values: &[i32]) -> bool {
    values.iter().any(|value| *value < 0)
}

pub fn all_are_positive(values: &[i32]) -> bool {
    !values.is_empty() && values.iter().all(|value| *value > 0)
}

pub fn take_until_non_positive(values: &[i32]) -> Vec<i32> {
    values
        .iter()
        .copied()
        .take_while(|value| *value > 0)
        .collect()
}

pub fn transform_values(values: &[i32], addend: i32) -> Vec<i32> {
    values.iter().map(|value| value + addend).collect()
}
