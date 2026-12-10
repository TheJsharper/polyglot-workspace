pub fn call_me<F, R>(f: F) -> R
where
    F: FnOnce() -> R,
{
    f()
}

pub fn call_twice<F, R>(f: F) -> (R, R)
where
    F: Fn() -> R,
{
    (f(), f())
}

pub fn apply_function<F>(value: i32, f: F) -> i32
where
    F: Fn(i32) -> i32,
{
    f(value)
}
