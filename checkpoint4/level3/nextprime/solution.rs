// Reference solution — copy into src/lib.rs.

fn is_prime(n: usize) -> bool {
    n > 1 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0)
}

pub fn next_prime(nbr: usize) -> usize {
    (nbr..).find(|&n| is_prime(n)).unwrap()
}
