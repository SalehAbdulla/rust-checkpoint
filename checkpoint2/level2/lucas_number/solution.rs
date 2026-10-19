// Reference solution — copy into src/lib.rs.

pub fn lucas_number(n: u32) -> u32 {
    let (mut a, mut b) = (2u32, 1u32);
    for _ in 0..n {
        (a, b) = (b, a + b);
    }
    a
}
