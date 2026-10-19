use std::ops::Add;

#[derive(Debug, PartialEq, Eq)]
pub struct Garage<T: Add<Output = T> + Copy> {
    pub left: Option<T>,
    pub right: Option<T>,
}

impl<T: Add<Output = T> + Copy> Garage<T> {
    pub fn move_to_right(&mut self) {
        todo!()
    }

    pub fn move_to_left(&mut self) {
        todo!()
    }
}
