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

pub fn find_until<F>(values: &[i32], mut predicate: F) -> Option<&i32>
where
    F: FnMut(i32) -> bool,
{
    values.iter().find(|&&value| predicate(value))
}
