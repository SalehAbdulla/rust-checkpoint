use std::collections::HashMap;

pub fn smallest(h: HashMap<&str, i32>) -> i32 {

    let mut res: i32 = i32::MAX;

    for (_, value) in &h {
        if *value < res{
            res = *value
        }
    }
    
    res
}
