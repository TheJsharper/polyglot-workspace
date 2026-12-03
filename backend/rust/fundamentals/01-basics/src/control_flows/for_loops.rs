pub fn example_for_loop(from: i32, to: i32) -> i32 {
    let mut i = from;
    for value in from..to {
        println!("{}", value);
        i = value + 1;
    }
    i
}
pub fn get_sum_from_array_for_loop(arr: &[i32]) -> i32 {
    let mut sum = 0;
    for &item in arr {
        sum += item;
    }
    sum
}
pub fn get_product_from_array_for_loop(arr: &[i32]) -> i32 {
    let mut product = 1;
    for &item in arr {
        product *= item;
    }
    product
}
pub fn get_average_from_array_for_loop(arr: &[i32]) -> f64 {
    if arr.is_empty() {
        return f64::NAN;
    }
    let mut sum = 0;
    for &item in arr {
        sum += item;
    }
    sum as f64 / arr.len() as f64
}
pub fn get_even_count_from_array_for_loop(arr: &[i32]) -> i32 {
    let mut count = 0;
    for &item in arr {
        if item % 2 == 0 {
            count += 1;
        }
    }
    count
}
pub fn get_odd_count_from_array_for_loop(arr: &[i32]) -> i32 {
    let mut count = 0;
    for &item in arr {
        if item % 2 != 0 {
            count += 1;
        }
    }
    count
}
pub fn find_in_array_for_loop(arr: &[i32], target: i32) -> bool {
    for &item in arr {
        if item == target {
            return true;
        }
    }
    false
}

pub fn find_index_in_array_for_loop(arr: &[i32], target: i32) -> Option<usize> {
    for (i, &item) in arr.iter().enumerate() {
        if item == target {
            return Some(i);
        }
    }
    None
}

pub fn find_last_index_in_array_for_loop(arr: &[i32], target: i32) -> Option<usize> {
    for (i, &item) in arr.iter().enumerate().rev() {
        if item == target {
            return Some(i);
        }
    }
    None
}
pub fn get_min_from_array_for_loop(arr: &[i32]) -> Option<i32> {
    if arr.is_empty() {
        return None;
    }
    let mut min = arr[0];
    for &item in arr {
        if item < min {
            min = item;
        }
    }
    Some(min)
}
pub fn get_max_from_array_for_loop(arr: &[i32]) -> Option<i32> {
    if arr.is_empty() {
        return None;
    }
    let mut max = arr[0];
    for &item in arr {
        if item > max {
            max = item;
        }
    }
    Some(max)
}
pub fn get_count_from_array_for_loop(arr: &[i32]) -> i32 {
    let mut count = 0;
    for _ in arr {
        count += 1;
    }
    count
}
pub fn get_sum_from_to(start: i32, end: i32) -> i32 {
    let mut sum = 0;
    for i in start..=end {
        sum += i;
    }
    sum
}
pub fn get_product_from_to(start: i32, end: i32) -> i32 {
    let mut product = 1;
    for i in start..=end {
        product *= i;
    }
    product
}

pub fn get_reverse_from_to(start: i32, end: i32) -> Vec<i32> {
    let mut result = Vec::new();
    for i in (start..=end).rev() {
        result.push(i);
    }
    result
}
pub fn iterate_array_for_loop(arr: &[i32]) -> Vec<i32> {
    let mut result = Vec::new();
    for &item in arr {
        result.push(item);
    }
    result
}
pub fn iterate_vec_for_loop(vec: &Vec<i32>) -> Vec<i32> {
    let mut result = Vec::new();
    for &item in vec.iter() {
        result.push(item);
    }
    result
}

pub fn find_in_vec_for_loop(vec: &Vec<i32>, target: i32) -> bool {
    for &item in vec.iter() {
        if item == target {
            return true;
        }
    }
    false
}
pub fn find_index_in_vec_for_loop(vec: &Vec<i32>, target: i32) -> Option<usize> {
    for (i, &item) in vec.iter().enumerate() {
        if item == target {
            return Some(i);
        }
    }
    None
}
pub fn find_name_in_vec_for_loop_return_str<'a>(
    vec: &'a Vec<String>,
    target: &str,
) -> Option<&'a String> {
    for item in vec.iter() {
        if item == target {
            return Some(item);
        }
    }
    None
}

pub fn example_iterating_names() {
    iterating_names(|message| println!("{message}"));
}

fn iterating_names(mut emit: impl FnMut(String)) {
    let names = vec!["Bob", "Frank", "Ferris"];

    for name in names.iter() {
        match name {
            &"Ferris" => emit(String::from("There is a rustacean among us!")),
            _ => emit(format!("Hello {}", name)),
        }
    }
}

pub fn example_consuming_names() {
    let names = vec!["Bob", "Frank", "Ferris"];

    for name in names.into_iter() {
        match name {
            "Ferris" => println!("There is a rustacean among us!"),
            _ => println!("Hello {}", name),
        }
    }
}

pub fn example_mutating_names() {
    let mut names = vec!["Bob", "Frank", "Ferris"];

    for name in names.iter_mut() {
        *name = match name {
            &mut "Ferris" => "There is a rustacean among us!",
            _ => "Hello",
        };
    }

    println!("{:?}", names);
}
