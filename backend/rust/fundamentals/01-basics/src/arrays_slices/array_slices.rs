pub fn first_element(array: &[i32]) -> Option<i32> {
    array.first().copied()
}

pub fn last_element(array: &[i32]) -> Option<i32> {
    array.last().copied()
}
pub fn array_length(array: &[i32]) -> usize {
    array.len()
}

pub fn array_sum(array: &[i32]) -> i32 {
    array.iter().copied().sum()
}

pub fn array_average(array: &[i32]) -> Option<f64> {
    if array.is_empty() {
        None
    } else {
        Some(array.iter().copied().sum::<i32>() as f64 / array.len() as f64)
    }
}
pub fn array_max(array: &[i32]) -> Option<i32> {
    array.iter().copied().max()
}

pub fn array_min(array: &[i32]) -> Option<i32> {
    array.iter().copied().min()
}

pub fn first_element_result(array: &[i32]) -> Result<i32, &'static str> {
    array.first().copied().ok_or("Array is empty")
}

pub fn last_element_result(array: &[i32]) -> Result<i32, &'static str> {
    array.last().copied().ok_or("Array is empty")
}
pub fn array_length_result(array: &[i32]) -> Result<usize, &'static str> {
    if array.is_empty() {
        Err("Array is empty")
    } else {
        Ok(array.len())
    }
}

pub fn array_sum_result(array: &[i32]) -> Result<i32, &'static str> {
    if array.is_empty() {
        Err("Array is empty")
    } else {
        Ok(array.iter().copied().sum())
    }
}

pub fn array_average_result(array: &[i32]) -> Result<f64, &'static str> {
    if array.is_empty() {
        Err("Array is empty")
    } else {
        Ok(array.iter().copied().sum::<i32>() as f64 / array.len() as f64)
    }
}

pub fn array_max_result(array: &[i32]) -> Result<i32, &'static str> {
    array.iter().copied().max().ok_or("Array is empty")
}

pub fn array_min_result(array: &[i32]) -> Result<i32, &'static str> {
    array.iter().copied().min().ok_or("Array is empty")
}

pub fn array_length_nonempty(array: &[i32]) -> usize {
    assert!(!array.is_empty(), "Array is empty");
    array.len()
}
pub fn array_sum_nonempty(array: &[i32]) -> Result<i32, &'static str> {
    if array.is_empty() {
        Err("Array is empty")
    } else {
        Ok(array.iter().copied().sum())
    }
}

pub fn array_average_nonempty(array: &[i32]) -> Result<f64, &'static str> {
    if array.is_empty() {
        Err("Array is empty")
    } else {
        Ok(array.iter().copied().sum::<i32>() as f64 / array.len() as f64)
    }
}

pub fn array_max_nonempty(array: &[i32]) -> Result<i32, &'static str> {
    if array.is_empty() {
        Err("Array is empty")
    } else {
        Ok(array.iter().copied().max().unwrap())
    }
}

pub fn array_min_nonempty(array: &[i32]) -> Result<i32, &'static str> {
    if array.is_empty() {
        Err("Array is empty")
    } else {
        Ok(array.iter().copied().min().unwrap())
    }
}

pub fn get_by_index_result(array: &[i32], index: usize) -> Result<i32, &'static str> {
    if index >= array.len() {
        Err("Index out of bounds")
    } else {
        Ok(array[index])
    }
}
pub fn initialize_all_the_same_value(array: &mut [i32], value: i32) -> Result<(), &'static str> {
    for elem in array.iter_mut() {
        *elem = value;
    }
    Ok(())
}

pub fn get_array_are_stack_allocated_bytes(array: &[i32]) -> Result<bool, &'static str> {
    if array.is_empty() {
        return Err("Array is empty");
    }
    let bytes = std::mem::size_of_val(array);
    let element_bytes = std::mem::size_of::<i32>();
    let expected = bytes / element_bytes;
    Ok(expected == array.len())
}

pub fn get_array_are_heap_allocated_bytes(array: &[i32]) -> Result<bool, &'static str> {
    if array.is_empty() {
        return Err("Array is empty");
    }
    let bytes = std::mem::size_of_val(array);
    let element_bytes = std::mem::size_of::<i32>();
    let expected = bytes / element_bytes;
    Ok(expected != array.len())
}

pub fn analyze_slice(slice: &[i32]) -> &[i32] {
    slice
}

pub fn analyze_mut_slice(slice: &mut [i32]) -> &mut [i32] {
    slice
}
pub fn is_array_contains(array: &[i32], value: i32) -> Result<bool, &'static str> {
    for i in 0..array.len() {
        if array[i] == value {
            return Ok(true);
        }
    }
    Ok(false)
}
