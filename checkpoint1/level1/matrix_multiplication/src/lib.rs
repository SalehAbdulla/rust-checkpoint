#[derive(Eq, Debug, PartialEq)]

pub struct Matrix(  pub( i32,  i32),  pub ( i32,  i32));

pub fn multiply(m: Matrix, k: i32) -> Matrix {
    Matrix((m.0 .0 * k, m.0 .1 * k), (m.1 .0 * k, m.1 .1 * k))
}
