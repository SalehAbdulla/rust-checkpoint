// Reference solution — copy into src/lib.rs.

use std::cell::{Ref, RefCell, RefMut};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Car {
    pub color: String,
    pub plate: String,
}

#[derive(Debug)]
pub struct RentalBusiness {
    pub car: RefCell<Car>,
}

impl RentalBusiness {
    pub fn rent_car(&self) -> Ref<'_, Car> {
        self.car.borrow()
    }

    pub fn sell_car(&self) -> Car {
        std::mem::take(&mut *self.car.borrow_mut())
    }

    pub fn repair_car(&self) -> RefMut<'_, Car> {
        self.car.borrow_mut()
    }

    pub fn change_car(&self, new_car: Car) {
        *self.car.borrow_mut() = new_car;
    }
}
