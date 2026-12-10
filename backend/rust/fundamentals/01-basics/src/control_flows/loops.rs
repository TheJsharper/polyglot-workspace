pub fn example_loop() {
    let mut count = 0;
    loop {
        count += 1;
        if count >= 5 {
            break;
        }
    }
}

pub fn example_loop_returning_value() -> i32 {
    let mut counter = 0;

    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;
        }
    };

    result
}

pub fn example_nested_labeled_loops() {
    nested_labeled_loops(|message| println!("{message}"));
}

fn nested_labeled_loops(mut emit: impl FnMut(&'static str)) {
    'outer: loop {
        emit("Entered the outer loop");

        loop {
            emit("Entered the inner loop");
            break 'outer;
        }
    }

    emit("Exited the outer loop");
}

#[cfg(test)]
mod tests {
    use super::nested_labeled_loops;

    #[test]
    fn nested_labeled_loops_exit_the_outer_loop() {
        let mut messages = Vec::new();
        nested_labeled_loops(|message| messages.push(message));
        assert_eq!(
            messages,
            [
                "Entered the outer loop",
                "Entered the inner loop",
                "Exited the outer loop",
            ]
        );
    }
}

pub fn get_sum(n: i32) -> i32 {
    let mut sum = 0;
    let mut i = 1;
    loop {
        if i > n {
            break;
        }
        sum += i;
        i += 1;
    }
    sum
}

pub fn get_max(n: i32) -> i32 {
    let mut max = 1;
    let mut i = 1;
    loop {
        if i > n {
            break;
        }
        if i > max {
            max = i;
        }
        i += 1;
    }
    max
}
pub fn get_min(n: i32) -> i32 {
    let mut min = 1;
    let mut i = 1;
    loop {
        if i > n {
            break;
        }
        if i < min {
            min = i;
        }
        i += 1;
    }
    min
}

pub fn get_product(n: i32) -> i32 {
    let mut product = 1;
    let mut i = 1;
    loop {
        if i > n {
            break;
        }
        product *= i;
        i += 1;
    }
    product
}

pub fn get_average(n: i32) -> f64 {
    let mut sum = 0;
    let mut i = 1;
    loop {
        if i > n {
            break;
        }
        sum += i;
        i += 1;
    }
    sum as f64 / n as f64
}

pub fn get_count(n: i32) -> i32 {
    let mut count = 0;
    let mut i = 1;
    loop {
        if i > n {
            break;
        }
        count += 1;
        i += 1;
    }
    count
}

pub fn get_even_count(n: i32) -> i32 {
    let mut count = 0;
    let mut i = 1;
    loop {
        if i > n {
            break;
        }
        if i % 2 == 0 {
            count += 1;
        }
        i += 1;
    }
    count
}

pub fn get_odd_count(n: i32) -> i32 {
    let mut count = 0;
    let mut i = 1;
    loop {
        if i > n {
            break;
        }
        if i % 2 != 0 {
            count += 1;
        }
        i += 1;
    }
    count
}

pub fn get_max_from_array(arr: &[i32]) -> i32 {
    let mut max = arr[0];
    let mut i = 0;
    loop {
        if i >= arr.len() {
            break;
        }
        if arr[i] > max {
            max = arr[i];
        }
        i += 1;
    }
    max
}

pub fn get_min_from_array(arr: &[i32]) -> i32 {
    let mut min = arr[0];
    let mut i = 0;
    loop {
        if i >= arr.len() {
            break;
        }
        if arr[i] < min {
            min = arr[i];
        }
        i += 1;
    }
    min
}

pub fn get_sum_from_array(arr: &[i32]) -> i32 {
    let mut sum = 0;
    let mut i = 0;
    loop {
        if i >= arr.len() {
            break;
        }
        sum += arr[i];
        i += 1;
    }
    sum
}

pub fn get_product_from_array(arr: &[i32]) -> i32 {
    let mut product = 1;
    let mut i = 0;
    loop {
        if i >= arr.len() {
            break;
        }
        product *= arr[i];
        i += 1;
    }
    product
}
pub fn get_average_from_array(arr: &[i32]) -> f64 {
    let mut sum = 0;
    let mut i = 0;
    loop {
        if i >= arr.len() {
            break;
        }
        sum += arr[i];
        i += 1;
    }
    sum as f64 / arr.len() as f64
}

pub fn get_even_count_from_array(arr: &[i32]) -> i32 {
    let mut count = 0;
    let mut i = 0;
    loop {
        if i >= arr.len() {
            break;
        }
        if arr[i] % 2 == 0 {
            count += 1;
        }
        i += 1;
    }
    count
}
pub fn get_odd_count_from_array(arr: &[i32]) -> i32 {
    let mut count = 0;
    let mut i = 0;
    loop {
        if i >= arr.len() {
            break;
        }
        if arr[i] % 2 != 0 {
            count += 1;
        }
        i += 1;
    }
    count
}
pub fn get_max_from_array_loop(arr: &[i32]) -> i32 {
    let mut max = arr[0];
    let mut i = 0;
    loop {
        if i >= arr.len() {
            break;
        }
        if arr[i] > max {
            max = arr[i];
        }
        i += 1;
    }
    max
}
pub fn get_min_from_array_loop(arr: &[i32]) -> i32 {
    let mut min = arr[0];
    let mut i = 0;
    loop {
        if i >= arr.len() {
            break;
        }
        if arr[i] < min {
            min = arr[i];
        }
        i += 1;
    }
    min
}
pub fn get_sum_from_array_loop(arr: &[i32]) -> i32 {
    let mut sum = 0;
    let mut i = 0;
    loop {
        if i >= arr.len() {
            break;
        }
        sum += arr[i];
        i += 1;
    }
    sum
}
pub fn get_product_from_array_loop(arr: &[i32]) -> i32 {
    let mut product = 1;
    let mut i = 0;
    loop {
        if i >= arr.len() {
            break;
        }
        product *= arr[i];
        i += 1;
    }
    product
}
