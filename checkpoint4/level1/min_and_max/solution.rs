// Reference solution — copy into src/lib.rs.

pub fn min_and_max(a: i32, b: i32, c: i32) -> (i32, i32) {
    (a.min(b).min(c), a.max(b).max(c))
}
