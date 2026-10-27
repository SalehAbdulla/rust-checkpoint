#[derive(PartialEq, Eq, Debug)]
pub enum PrimeErr {
    Even,
    Divider(usize),
}

pub fn prime_checker(n: usize) ->  Option<Result<usize, PrimeErr>> {
    if n <= 1 {
        return None;
    }

    if n == 2 {
        return Some(Ok(n));
    }

    if n %2 == 0 {
        return Some(Err(PrimeErr::Even));
    }

    let mut d = 3;

    while d*d <= n {
        if n % d == 0 {
            return Some(Err(PrimeErr::Divider(d)));
        }   
        d += 2;
    }
    Some(Ok(n))
}
