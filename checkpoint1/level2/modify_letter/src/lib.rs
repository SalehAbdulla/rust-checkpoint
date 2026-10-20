pub fn remove_letter_sensitive(s: &str, letter: char) -> String {
    s.chars()
    .filter(|&c| c != letter)
    .collect()
}

pub fn remove_letter_insensitive(s: &str, letter: char) -> String {
    s.chars()
    .filter(|&c| !c.eq_ignore_ascii_case(&letter))
    .collect()
}

pub fn swap_letter_case(s: &str, letter: char) -> String {
    s.chars()
    .map(|s| {
        if s.eq_ignore_ascii_case(&letter) {
            if s.is_ascii_lowercase(){
                s.to_ascii_uppercase()
            } else {
                s.to_ascii_lowercase()
            }
        } else {
            s
        }
    })
    .collect()
}