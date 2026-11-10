


pub fn is_prime(n: u64) -> bool {
    n > 1 && (2..).take_while(|d| d*d <= n)
                .all(|d| n % d != 0)
}


pub fn prev_prime(n: u64) -> u64  {
    (2..n).rev().find(|&d| is_prime(d)).unwrap_or(0)
}
