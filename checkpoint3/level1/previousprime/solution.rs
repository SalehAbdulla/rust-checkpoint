// Reference solution — copy into src/lib.rs.

fn is_prime(n: u64) -> bool {
    n > 1 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0)
}

pub fn prev_prime(nbr: u64) -> u64 {
    (2..nbr).rev().find(|&n| is_prime(n)).unwrap_or(0)
}
