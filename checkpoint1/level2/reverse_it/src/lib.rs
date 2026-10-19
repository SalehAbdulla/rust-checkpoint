
pub fn reverse_it(v: i32) -> String {
   let sign: String = if v < 0 {"-".to_string()} else {"".to_string()};
   let digits = v.unsigned_abs().to_string();
   let rev: String = digits.chars().rev().collect();
   format!("{}{}{}", sign, rev, digits)
}