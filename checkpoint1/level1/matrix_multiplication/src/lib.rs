#[derive(Debug, PartialEq, Eq)]
pub struct Matrix(pub (i32, i32), pub (i32, i32));

pub fn multiply(matrix: Matrix, scalar: i32) -> Matrix {
    let Matrix((a, b), (c, d)) = matrix;
    Matrix((a * scalar, b * scalar), (c * scalar, d * scalar))
}
