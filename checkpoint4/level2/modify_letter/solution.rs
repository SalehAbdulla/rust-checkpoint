// Reference solution — copy into src/lib.rs.

pub fn remove_letter_sensitive(s: &str, letter: char) -> String {
    s.chars().filter(|c| *c != letter).collect()
}

pub fn remove_letter_insensitive(s: &str, letter: char) -> String {
    s.chars()
        .filter(|c| !c.eq_ignore_ascii_case(&letter))
        .collect()
}

pub fn swap_letter_case(s: &str, letter: char) -> String {
    s.chars()
        .map(|c| match c.eq_ignore_ascii_case(&letter) {
            true if c.is_ascii_lowercase() => c.to_ascii_uppercase(),
            true => c.to_ascii_lowercase(),
            false => c,
        })
        .collect()
}
