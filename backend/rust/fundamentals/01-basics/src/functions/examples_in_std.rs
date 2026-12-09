pub fn get_vec_iter(vec: Vec<i32>) -> impl Iterator<Item = i32> {
    vec.into_iter()
}

pub fn get_vec_iter_ref(vec: &Vec<i32>) -> impl Iterator<Item = &i32> {
    vec.iter()
}
pub fn get_vec_iter_mut(vec: &mut Vec<i32>) -> impl Iterator<Item = &mut i32> {
    vec.iter_mut()
}
pub fn get_any_iter<T>(vec: Vec<T>) -> impl Iterator<Item = T> {
    vec.into_iter()
}

pub fn any_owned(vec: Vec<i32>, target: i32) -> bool {
    vec.into_iter().any(|value| value == target)
}

pub fn any_borrowed(vec: &[i32], target: i32) -> bool {
    vec.iter().any(|&value| value == target)
}

pub fn length_and_first(vec: &[i32]) -> (usize, Option<i32>) {
    (vec.len(), vec.first().copied())
}

pub fn first_with_indexing(vec: &[i32]) -> i32 {
    vec[0]
}

pub fn get_odd_values_from_array(arr: &[i32]) -> bool {
    arr.iter().any(|&x| x != 2)
}

pub fn get_even_values_from_array(arr: &[i32]) -> bool {
    arr.iter().any(|&x| x == 2)
}

pub fn get_odd_values_from_vec(vec: &Vec<i32>) -> bool {
    vec.iter().any(|&x| x != 2)
}

pub fn get_even_values_from_vec(vec: &Vec<i32>) -> bool {
    vec.iter().any(|&x| x == 2)
}

pub fn get_odd_values_from_array_into_iter(arr: &[i32]) -> bool {
    arr.iter().any(|&x| x != 2)
}

pub fn get_even_values_from_array_into_iter(arr: &[i32]) -> bool {
    arr.iter().any(|&x| x == 2)
}
