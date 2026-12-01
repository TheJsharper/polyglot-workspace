#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Matrix(pub f32, pub f32, pub f32, pub f32);


pub fn reverse(pair: (i32, bool)) -> (bool, i32) {
    (pair.1, pair.0)
}

pub fn swap(pair: (i32, bool)) -> (bool, i32) {
    (pair.1, pair.0)
}

pub fn first(pair: (i32, bool)) -> i32 {
    pair.0
}

pub fn second(pair: (i32, bool)) -> bool {
    pair.1
}

pub fn long_tuple() -> (u8, u16, u32, u64, i8, i16, i32, i64, f32, f64, char, bool) {
    (
        1u8, 2u16, 3u32, 4u64, -1i8, -2i16, -3i32, -4i64, 0.1f32, 0.2f64, 'a', true,
    )
}

pub fn nested_tuple() -> ((i32, bool), (char, f64)) {
    ((42, true), ('a', 0.2f64))
}

pub fn tuple_of_tuples() -> ((i32, i32), (i32, i32)) {
    ((1, 2), (3, 4))
}

pub fn mixed_tuple() -> (i32, (bool, char), f64) {
    (42, (true, 'a'), 0.2f64)
}

pub fn empty_tuple() -> () {
    ()
}

pub fn single_element_tuple() -> (i32,) {
    (42,)
}
pub fn pair_of_pairs() -> ((i32, i32), (i32, i32)) {
    ((42, 43), (44, 45))
}

pub fn pair() -> (i32, i32) {
    (42, 43)
}

pub fn double_element_tuple() -> (i32, i32) {
    (42, 43)
}
pub fn triple_element_tuple() -> (i32, i32, i32) {
    (42, 43, 44)
}

pub fn quadruple_element_tuple() -> (i32, i32, i32, i32) {
    (42, 43, 44, 45)
}
pub fn quintuple_element_tuple() -> (i32, i32, i32, i32, i32) {
    (42, 43, 44, 45, 46)
}

pub fn destructure_pair(pair: (i32, i32)) -> (i32, i32) {
    let (a, b) = pair;
    (a, b)
}

pub fn create_matrix(a: f32, b: f32, c: f32, d: f32) -> Matrix {
    Matrix(a, b, c, d)
}

pub fn transpose_matrix(matrix: Matrix) -> Matrix {
    let Matrix(a, b, c, d) = matrix;
    Matrix(a, c, b, d)
}

pub fn add_matrices(matrix1: Matrix, matrix2: Matrix) -> Matrix {
    let Matrix(a1, b1, c1, d1) = matrix1;
    let Matrix(a2, b2, c2, d2) = matrix2;
    Matrix(a1 + a2, b1 + b2, c1 + c2, d1 + d2)
}

pub fn multiply_matrices(matrix1: Matrix, matrix2: Matrix) -> Matrix {
    let Matrix(a1, b1, c1, d1) = matrix1;
    let Matrix(a2, b2, c2, d2) = matrix2;
    Matrix(
        a1 * a2 + b1 * c2,
        a1 * b2 + b1 * d2,
        c1 * a2 + d1 * c2,
        c1 * b2 + d1 * d2,
    )
}

pub fn scale_matrix(matrix: Matrix, scalar: f32) -> Matrix {
    let Matrix(a, b, c, d) = matrix;
    Matrix(a * scalar, b * scalar, c * scalar, d * scalar)
}

pub fn determinant_matrix(matrix: Matrix) -> f32 {
    let Matrix(a, b, c, d) = matrix;
    a * d - b * c
}

pub fn inverse_matrix(matrix: Matrix) -> Matrix {
    let Matrix(a, b, c, d) = matrix;
    let det = a * d - b * c;
    Matrix(d / det, -b / det, -c / det, a / det)
}

pub fn is_invertible(matrix: Matrix) -> bool {
    let Matrix(a, b, c, d) = matrix;
    let det = a * d - b * c;
    det != 0.0
}

pub fn transpose_and_add_matrices(matrix1: Matrix, matrix2: Matrix) -> Matrix {
    let transposed_matrix1 = transpose_matrix(matrix1);
    add_matrices(transposed_matrix1, matrix2)
}