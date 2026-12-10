pub fn example_while_loop() -> i32 {
    let mut count = 0;
    while count < 5 {
        count += 1;
    }
    count
}
pub fn example_while_loop_returning_value() -> i32 {
    let mut count = 0;
    while count < 5 {
        count += 1;
    }
    count * 4
}
pub fn example_nested_while_loops() -> i32 {
    let mut outer_count = 0;
    while outer_count < 3 {
        let mut inner_count = 0;
        while inner_count < 2 {
            inner_count += 1;
        }
        outer_count += 1;
    }
    outer_count
}

pub fn get_sum_while_loop(n: i32) -> i32 {
    let mut sum = 0;
    let mut i = 1;
    while i <= n {
        sum += i;
        i += 1;
    }
    sum
}
pub fn get_product_while_loop(n: i32) -> i32 {
    let mut product = 1;
    let mut i = 1;
    while i <= n {
        product *= i;
        i += 1;
    }
    product
}

pub fn get_average_while_loop(n: i32) -> f64 {
    if n <= 0 {
        return f64::NAN;
    }
    let mut sum = 0;
    let mut i = 1;
    while i <= n {
        sum += i;
        i += 1;
    }
    sum as f64 / n as f64
}
pub fn get_count_while_loop(n: i32) -> i32 {
    if n <= 0 {
        return 0;
    }
    let mut count = 0;
    let mut i = 1;
    while i <= n {
        count += 1;
        i += 1;
    }
    count
}
pub fn get_even_count_while_loop(n: i32) -> i32 {
    if n <= 0 {
        return 0;
    }
    let mut count = 0;
    let mut i = 1;
    while i <= n {
        if i % 2 == 0 {
            count += 1;
        }
        i += 1;
    }
    count
}

pub fn get_odd_count_while_loop(n: i32) -> i32 {
    if n <= 0 {
        return 0;
    }
    let mut count = 0;
    let mut i = 1;
    while i <= n {
        if i % 2 != 0 {
            count += 1;
        }
        i += 1;
    }
    count
}
pub fn get_max_while_loop(n: i32) -> i32 {
    if n <= 0 {
        return 1;
    }
    let mut max = 1;
    let mut i = 1;
    while i <= n {
        if i > max {
            max = i;
        }
        i += 1;
    }
    max
}
pub fn get_min_while_loop(n: i32) -> i32 {
    if n <= 0 {
        return 1;
    }
    let mut min = 1;
    let mut i = 1;
    while i <= n {
        if i < min {
            min = i;
        }
        i += 1;
    }
    min
}
pub fn get_max_from_array_while_loop(arr: &[i32]) -> i32 {
    if arr.is_empty() {
        return 1;
    }
    let mut max = arr[0];
    let mut i = 0;
    while i < arr.len() {
        if arr[i] > max {
            max = arr[i];
        }
        i += 1;
    }
    max
}
pub fn get_min_from_array_while_loop(arr: &[i32]) -> i32 {
    if arr.is_empty() {
        return 1;
    }
    let mut min = arr[0];
    let mut i = 0;
    while i < arr.len() {
        if arr[i] < min {
            min = arr[i];
        }
        i += 1;
    }
    min
}
pub fn get_sum_from_array_while_loop(arr: &[i32]) -> i32 {
    if arr.is_empty() {
        return 0;
    }
    let mut sum = 0;
    let mut i = 0;
    while i < arr.len() {
        sum += arr[i];
        i += 1;
    }
    sum
}
pub fn get_average_from_array_while_loop(arr: &[i32]) -> f64 {
    if arr.is_empty() {
        return f64::NAN;
    }
    let mut sum = 0;
    let mut i = 0;
    while i < arr.len() {
        sum += arr[i];
        i += 1;
    }
    sum as f64 / arr.len() as f64
}
pub fn get_even_count_from_array_while_loop(arr: &[i32]) -> i32 {
    if arr.is_empty() {
        return 0;
    }
    let mut count = 0;
    let mut i = 0;
    while i < arr.len() {
        if arr[i] % 2 == 0 {
            count += 1;
        }
        i += 1;
    }
    count
}
pub fn get_odd_count_from_array_while_loop(arr: &[i32]) -> i32 {
    if arr.is_empty() {
        return 0;
    }
    let mut count = 0;
    let mut i = 0;
    while i < arr.len() {
        if arr[i] % 2 != 0 {
            count += 1;
        }
        i += 1;
    }
    count
}
pub fn find_in_array_while_loop(arr: &[i32], target: i32) -> bool {
    if arr.is_empty() {
        return false;
    }
    let mut i = 0;
    while i < arr.len() {
        if arr[i] == target {
            return true;
        }
        i += 1;
    }
    false
}

pub fn find_index_in_array_while_loop(arr: &[i32], target: i32) -> Option<usize> {
    if arr.is_empty() {
        return None;
    }
    let mut i = 0;
    while i < arr.len() {
        if arr[i] == target {
            return Some(i);
        }
        i += 1;
    }
    None
}
pub fn find_last_index_in_array_while_loop(arr: &[i32], target: i32) -> Option<usize> {
    if arr.is_empty() {
        return None;
    }
    let mut i = arr.len();
    while i > 0 {
        i -= 1;
        if arr[i] == target {
            return Some(i);
        }
    }
    None
}
