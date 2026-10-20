use std::collections::HashMap;

pub fn smallest(h: HashMap<&str, i32>) -> i32 {
    let mut res: i32 = i32::MAX;

    for (_, v) in h {
        if v < res {
            res = v;
        }
    }

    res
}