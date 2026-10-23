// Reference solution — copy into src/lib.rs.

use std::collections::HashMap;

pub fn counting_words(words: &str) -> HashMap<String, u32> {
    let mut m = HashMap::new();
    for w in words.split(|c: char| !c.is_alphanumeric() && c != '\'') {
        let w = w.trim_matches('\'').to_lowercase();
        if !w.is_empty() {
            *m.entry(w).or_insert(0) += 1;
        }
    }
    m
}
