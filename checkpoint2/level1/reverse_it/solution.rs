// Reference solution — copy into src/lib.rs.

pub fn reverse_it(v: i32) -> String {
    let digits = v.unsigned_abs().to_string();
    let sign = if v < 0 { "-" } else { "" };
    format!("{sign}{}{digits}", digits.chars().rev().collect::<String>())
}
