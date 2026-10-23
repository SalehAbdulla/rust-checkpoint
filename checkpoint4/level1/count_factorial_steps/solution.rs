// Reference solution — copy into src/lib.rs.

pub fn count_factorial_steps(factorial: u64) -> u64 {
    if factorial < 2 {
        return 0;
    }
    let (mut n, mut f) = (1u64, 1u64);
    while f < factorial {
        n += 1;
        f *= n;
    }
    if f == factorial { n } else { 0 }
}
