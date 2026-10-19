// Reference solution — copy into src/lib.rs.

#[derive(PartialEq, Eq, Debug)]
pub enum PrimeErr {
    Even,
    Divider(usize),
}

pub fn prime_checker(nb: usize) -> Option<Result<usize, PrimeErr>> {
    if nb < 2 {
        return None;
    }
    if nb == 2 {
        return Some(Ok(nb));
    }
    if nb % 2 == 0 {
        return Some(Err(PrimeErr::Even));
    }
    let mut d = 3;
    while d * d <= nb {
        if nb % d == 0 {
            return Some(Err(PrimeErr::Divider(d)));
        }
        d += 2;
    }
    Some(Ok(nb))
}
