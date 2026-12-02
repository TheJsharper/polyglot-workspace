pub struct ComplexConversion {
    pub real: f64,
    pub imag: f64,
}

impl From<f64> for ComplexConversion {
    fn from(value: f64) -> Self {
        ComplexConversion {
            real: value,
            imag: 0.0,
        }
    }
}
impl From<i32> for ComplexConversion {
    fn from(value: i32) -> Self {
        ComplexConversion {
            real: value as f64,
            imag: 0.0,
        }
    }
}

pub fn get_complex_from_f64(value: f64) -> ComplexConversion {
    ComplexConversion::from(value)
}
pub fn get_complex_from_i32(value: i32) -> ComplexConversion {
    ComplexConversion::from(value)
}
pub fn get_complex_from_u32(value: u32) -> ComplexConversion {
    ComplexConversion {
        real: value as f64,
        imag: 0.0,
    }
}
pub fn get_complex_from_i64(value: i64) -> ComplexConversion {
    ComplexConversion {
        real: value as f64,
        imag: 0.0,
    }
}
pub fn get_complex_from_u64(value: u64) -> ComplexConversion {
    ComplexConversion {
        real: value as f64,
        imag: 0.0,
    }
}
pub fn get_complex_from_isize(value: isize) -> ComplexConversion {
    ComplexConversion {
        real: value as f64,
        imag: 0.0,
    }
}
pub fn get_complex_from_usize(value: usize) -> ComplexConversion {
    ComplexConversion {
        real: value as f64,
        imag: 0.0,
    }
}
pub fn get_complex_from_f32(value: f32) -> ComplexConversion {
    ComplexConversion {
        real: value as f64,
        imag: 0.0,
    }
}
pub fn get_complex_from_char(value: char) -> ComplexConversion {
    ComplexConversion {
        real: value as u32 as f64,
        imag: 0.0,
    }
}
pub fn get_complex_from_bool(value: bool) -> ComplexConversion {
    ComplexConversion {
        real: if value { 1.0 } else { 0.0 },
        imag: 0.0,
    }
}
pub fn get_complex_from_string(value: &str) -> ComplexConversion {
    let parsed_value = value.parse::<f64>().unwrap_or(0.0);
    ComplexConversion {
        real: parsed_value,
        imag: 0.0,
    }
}

pub fn get_complex_from_option(value: Option<f64>) -> ComplexConversion {
    let parsed_value = value.unwrap_or(0.0);
    ComplexConversion {
        real: parsed_value,
        imag: 0.0,
    }
}
pub fn get_complex_from_result(value: Result<f64, impl std::fmt::Debug>) -> ComplexConversion {
    let parsed_value = value.unwrap_or(0.0);
    ComplexConversion {
        real: parsed_value,
        imag: 0.0,
    }
}

pub fn get_complex_from_tuple(value: (f64, f64)) -> ComplexConversion {
    ComplexConversion {
        real: value.0,
        imag: value.1,
    }
}
