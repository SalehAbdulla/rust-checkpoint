
pub fn reverse_it(v: i32) -> String {
   
   let digits = v.unsigned_abs().to_string();
   let rev: String = digits.chars().rev().collect();
   let sign: &str = if v < 0 {"-"} else {""};

   format!("{}{}{}", sign, rev, digits)
}
