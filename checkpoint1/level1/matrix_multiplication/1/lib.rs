#[derive(Debug)]

pub struct Matrix(pub (i32, i32), pub (i32, i32));

pub fn multiply(m:Matrix, multiplyer: i32) -> Matrix {
    Matrix(
        (m.0.0 * multiplyer, m.0.1 * multiplyer),
        (m.1.0 * multiplyer, m.1.1 * multiplyer)
    )
}
