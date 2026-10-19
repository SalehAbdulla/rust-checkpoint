use std::collections::HashMap;

pub fn counting_words(words: &str) -> HashMap<String, u32> {
    let mut m = HashMap::new();

    for w in words.split(|c:char| !c.is_alphanumeric() && c != '\'' )
    {
        // Edge case 'word' surronded quotes
        let w = w.trim_matches('\'').to_lowercase();
        // Edge case empty element
        if !w.is_empty() {
            *m.entry(w).or_insert(0) += 1
        }
    }

    m
}

