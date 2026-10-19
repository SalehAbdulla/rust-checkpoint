use std::collections::HashMap;

pub fn smallest(h: HashMap<&str, i32>) -> i32 {
    let mut sm = i32::MAX;
    for i in h.values() {
        if *i < sm {
            sm = *i
        }
    }
    sm    
}
