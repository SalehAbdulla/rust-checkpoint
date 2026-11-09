// Reference solution — copy into src/lib.rs.

pub fn count_factorial_steps(factorial: u64) -> u64 {
    if factorial < 2 {
        return 0;
    }

    let (mut a, mut b) = (1u64, 1u64);
    while b < factorial {
        a += 1;
        b *= a;
    }
    if b == factorial {a} else {0}
}
