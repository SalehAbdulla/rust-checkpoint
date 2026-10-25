pub fn reverse_it(v: i32) -> String { 
   let sign = if v < 0 {"-"} else {""};
   let digits: String = v.unsigned_abs().to_string();
   let rev: String = digits.chars().rev().collect();
   format!("{}{}{}", sign, rev, digits)
}
