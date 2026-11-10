

pub fn is_prime(n: usize) -> bool {
    (n > 1) && (2..).take_while(|d| d * d <= n)
                    .all(|d| n % d != 0)
}


pub fn next_prime(n: usize) -> usize {
    (n..).find(|&d| is_prime(d)).unwrap()
}