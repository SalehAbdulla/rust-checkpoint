// Reference solution — copy into src/lib.rs.

pub fn inv_pyramid(v: String, i: usize) -> Vec<String> {
    (1..=i)
        .chain((1..i).rev())
        .map(|n| format!("{}{}", " ".repeat(n), v.repeat(n)))
        .collect()
}
