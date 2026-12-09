pub fn find_from_vec(vec: &[i32], value: i32) -> Option<i32> {
    vec.iter().find(|&&item| item == value).copied()
}

pub fn find_from_array(arr: &[i32], value: i32) -> Option<i32> {
    arr.iter().find(|&&item| item == value).copied()
}

pub fn find_from_slice(slice: &[i32], value: i32) -> Option<i32> {
    slice.iter().find(|&&item| item == value).copied()
}

pub fn find_from_iter<I>(iter: I, value: i32) -> Option<i32>
where
    I: IntoIterator<Item = i32>,
{
    iter.into_iter().find(|&x| x == value)
}

pub fn find_position_from_vec(vec: &Vec<i32>, value: i32) -> Option<usize> {
    vec.iter().position(|&x| x == value)
}

pub fn find_position_from_array(arr: &[i32], value: i32) -> Option<usize> {
    arr.iter().position(|&x| x == value)
}

pub fn find_position_from_slice(slice: &[i32], value: i32) -> Option<usize> {
    slice.iter().position(|&x| x == value)
}

pub fn find_position_from_iter<I>(iter: I, value: i32) -> Option<usize>
where
    I: IntoIterator<Item = i32>,
{
    iter.into_iter().position(|x| x == value)
}

pub fn find_map_from_array<F, T>(arr: &[i32], f: F) -> Option<T>
where
    F: FnMut(&i32) -> Option<T>,
{
    arr.iter().find_map(f)
}

pub fn find_map_from_slice<F, T>(slice: &[i32], f: F) -> Option<T>
where
    F: FnMut(&i32) -> Option<T>,
{
    slice.iter().find_map(f)
}

pub fn find_map_from_iter<I, F, T>(iter: I, f: F) -> Option<T>
where
    I: IntoIterator<Item = i32>,
    F: FnMut(i32) -> Option<T>,
{
    iter.into_iter().find_map(f)
}
