pub fn apply_once<F>(f: F)
where
    F: FnOnce(),
{
    f();
}

pub fn transform<F>(value: i32, f: F) -> i32
where
    F: Fn(i32) -> i32,
{
    f(value)
}

pub fn apply_twice<F>(initial: i32, mut f: F) -> i32
where
    F: FnMut(i32) -> i32,
{
    let first = f(initial);
    f(first)
}

pub fn repeat<F>(times: usize, f: F) -> Vec<String>
where
    F: Fn() -> String,
{
    (0..times).map(|_| f()).collect()
}

pub fn collect_updates<F>(initial: i32, steps: usize, mut f: F) -> Vec<i32>
where
    F: FnMut(i32) -> i32,
{
    let mut value = initial;

    (0..steps)
        .map(|_| {
            value = f(value);
            value
        })
        .collect()
}

pub fn consume_once<F, R>(f: F) -> R
where
    F: FnOnce() -> R,
{
    f()
}
