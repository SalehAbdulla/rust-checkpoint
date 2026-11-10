pub fn inv_pyramid(v: String, i: usize) -> Vec<String> {
    (1..=i)
    .chain((1..i).rev())
    .map(|i| format!("{}{}", " ".repeat(i), v.repeat(i)))
    .collect()
}
