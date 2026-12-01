use basics::tuples::*;

#[test]
fn test_reverse() {
    let pair = (42, true);
    let reversed = reverse(pair);
    assert_eq!(reversed, (true, 42));
}

#[test]
fn test_swap() {
    let pair = (42, true);
    let swapped = swap(pair);
    assert_eq!(swapped, (true, 42));
}
#[test]
fn test_first() {
    let pair = (42, true);
    let first_element = first(pair);
    assert_eq!(first_element, 42);
}

#[test]
fn test_second() {
    let pair = (42, true);
    let second_element = second(pair);
    assert_eq!(second_element, true);
}

#[test]
fn test_long_tuple() {
    let tuple = long_tuple();
    assert_eq!(
        tuple,
        (
            1u8, 2u16, 3u32, 4u64, -1i8, -2i16, -3i32, -4i64, 0.1f32, 0.2f64, 'a', true
        )
    );
}
#[test]
fn test_nested_tuple() {
    let tuple = nested_tuple();
    assert_eq!(tuple, ((42, true), ('a', 0.2f64)));
}
#[test]
fn test_tuple_of_tuples() {
    let tuple = tuple_of_tuples();
    assert_eq!(tuple, ((1, 2), (3, 4)));
}
#[test]
fn test_mixed_tuple() {
    let tuple = mixed_tuple();
    assert_eq!(tuple, (42, (true, 'a'), 0.2f64));
}
#[test]
fn test_empty_tuple() {
    let tuple = empty_tuple();
    assert_eq!(tuple, ());
}

#[test]
fn test_single_element_tuple() {
    let tuple = single_element_tuple();
    assert_eq!(tuple, (42,));
}
#[test]
fn test_pair_of_pairs() {
    let tuple = pair_of_pairs();
    assert_eq!(tuple, ((42, 43), (44, 45)));
}

#[test]
fn test_pair() {
    let tuple = pair();
    assert_eq!(tuple, (42, 43));
}

#[test]
fn test_double_element_tuple() {
    let tuple = double_element_tuple();
    assert_eq!(tuple, (42, 43));
}

#[test]
fn test_triple_element_tuple() {
    let tuple = triple_element_tuple();
    assert_eq!(tuple, (42, 43, 44));
}

#[test]
fn test_quadruple_element_tuple() {
    let tuple = quadruple_element_tuple();
    assert_eq!(tuple, (42, 43, 44, 45));
}

#[test]
fn test_quintuple_element_tuple() {
    let tuple = quintuple_element_tuple();
    assert_eq!(tuple, (42, 43, 44, 45, 46));
}

#[test]
fn test_destructure_pair() {
    let pair = (42, 43);
    let result = destructure_pair(pair);
    assert_eq!(result, (42, 43));
}
#[test]
fn test_create_matrix() {
    let matrix = create_matrix(1.0, 2.0, 3.0, 4.0);
    assert_eq!(matrix, Matrix(1.0, 2.0, 3.0, 4.0));
}

#[test]
fn test_transpose_matrix() {
    let matrix = create_matrix(1.0, 2.0, 3.0, 4.0);
    let transposed = transpose_matrix(matrix);
    assert_eq!(transposed, Matrix(1.0, 3.0, 2.0, 4.0));
}

#[test]
fn test_add_matrices() {
    let matrix1 = create_matrix(1.0, 2.0, 3.0, 4.0);
    let matrix2 = create_matrix(5.0, 6.0, 7.0, 8.0);
    let result = add_matrices(matrix1, matrix2);
    assert_eq!(result, Matrix(6.0, 8.0, 10.0, 12.0));
}

#[test]
fn test_multiply_matrices() {
    let matrix1 = create_matrix(1.0, 2.0, 3.0, 4.0);
    let matrix2 = create_matrix(5.0, 6.0, 7.0, 8.0);
    let result = multiply_matrices(matrix1, matrix2);
    assert_eq!(result, Matrix(19.0, 22.0, 43.0, 50.0));
}

#[test]
fn test_scale_matrix() {
    let matrix = create_matrix(1.0, 2.0, 3.0, 4.0);
    let result = scale_matrix(matrix, 2.0);
    assert_eq!(result, Matrix(2.0, 4.0, 6.0, 8.0));
}

#[test]
fn test_determinant_matrix() {
    let matrix = create_matrix(1.0, 2.0, 3.0, 4.0);
    let result = determinant_matrix(matrix);
    assert_eq!(result, -2.0);
}

#[test]
fn test_inverse_matrix() {
    let matrix = create_matrix(1.0, 2.0, 3.0, 4.0);
    let result = inverse_matrix(matrix);
    assert_eq!(result, Matrix(-2.0, 1.0, 1.5, -0.5));
}

#[test]
fn test_is_invertible() {
    let matrix = create_matrix(1.0, 2.0, 3.0, 4.0);
    let result = is_invertible(matrix);
    assert_eq!(result, true);
}

#[test]
fn test_transpose_and_add_matrices() {
    let matrix1 = create_matrix(1.0, 2.0, 3.0, 4.0);
    let matrix2 = create_matrix(5.0, 6.0, 7.0, 8.0);
    let result = transpose_and_add_matrices(matrix1, matrix2);
    assert_eq!(result, Matrix(6.0, 9.0, 9.0, 12.0));
}
