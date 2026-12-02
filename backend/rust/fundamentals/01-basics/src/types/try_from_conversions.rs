pub struct EvenNumber(pub i32);

impl TryFrom<i32> for EvenNumber {
    type Error = ();

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        if value % 2 == 0 {
            Ok(EvenNumber(value))
        } else {
            Err(())
        }
    }
}

impl TryFrom<u32> for EvenNumber {
    type Error = ();

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        if value % 2 == 0 {
            Ok(EvenNumber(value as i32))
        } else {
            Err(())
        }
    }
}

impl TryFrom<i64> for EvenNumber {
    type Error = ();

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        if value % 2 == 0 {
            Ok(EvenNumber(value as i32))
        } else {
            Err(())
        }
    }
}

pub fn try_into_even_number(value: i32) -> Result<EvenNumber, ()> {
    EvenNumber::try_from(value)
}
pub fn try_into_even_number_from_u32(value: u32) -> Result<EvenNumber, ()> {
    EvenNumber::try_from(value)
}
pub fn try_into_even_number_from_i64(value: i64) -> Result<EvenNumber, ()> {
    EvenNumber::try_from(value)
}
pub fn try_into_even_number_from_usize(value: usize) -> Result<EvenNumber, ()> {
    EvenNumber::try_from(value as u32)
}

pub fn try_into_even_number_from_isize(value: isize) -> Result<EvenNumber, ()> {
    EvenNumber::try_from(value as i32)
}

pub fn try_into_even_number_from_u64(value: u64) -> Result<EvenNumber, ()> {
    EvenNumber::try_from(value as i32)
}

pub fn try_into_even_number_from_i128(value: i128) -> Result<EvenNumber, ()> {
    EvenNumber::try_from(value as i32)
}

pub fn try_into_even_number_from_u128(value: u128) -> Result<EvenNumber, ()> {
    EvenNumber::try_from(value as i32)
}
pub fn try_into_even_number_from_i16(value: i16) -> Result<EvenNumber, ()> {
    EvenNumber::try_from(value as i32)
}
pub fn try_into_even_number_from_u16(value: u16) -> Result<EvenNumber, ()> {
    EvenNumber::try_from(value as i32)
}

pub fn try_into_even_number_from_i8(value: i8) -> Result<EvenNumber, ()> {
    EvenNumber::try_from(value as i32)
}

pub fn try_into_even_number_from_u8(value: u8) -> Result<EvenNumber, ()> {
    EvenNumber::try_from(value as i32)
}

