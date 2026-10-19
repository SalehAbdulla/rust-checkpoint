use std::cmp::*;

pub fn min_and_max(nb_1: i32, nb_2: i32, nb_3: i32) -> (i32, i32) {

    (min(nb_1, nb_2).min(nb_3), max(nb_1, nb_2).max(nb_3))

}