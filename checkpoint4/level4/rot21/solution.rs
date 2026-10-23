// Reference solution — copy into src/lib.rs.

pub fn rot21(input: &str) -> String {
    input
        .chars()
        .map(|c| {
            if c.is_ascii_alphabetic() {
                let base = if c.is_ascii_uppercase() { b'A' } else { b'a' };
                (((c as u8 - base + 21) % 26) + base) as char
            } else {
                c
            }
        })
        .collect()
}
