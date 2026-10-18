#[derive(Debug, PartialEq, Eq)]
struct Matrix((i32, i32), (i32, i32));

fn multiply(matrix: Matrix, scalar: i32) -> Matrix {
    let Matrix((a, b), (c, d)) = matrix;
    Matrix((a * scalar, b * scalar), (c * scalar, d * scalar))
}

fn main() {
    let matrix = Matrix((1, 3), (4, 5));
    println!("Original matrix {:?}", matrix);
    println!("Matrix after multiply {:?}", multiply(matrix, 3));
}
