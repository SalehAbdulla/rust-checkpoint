use matrix_app::*;

fn main(){
    let matrix = Matrix((1, 3), (4, 5));

    println!("{:?}", matrix);

    println!("{:?}", multiply(matrix, 2));

}