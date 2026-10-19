pub fn reverse_it(v: i32) -> String {
   let digits = v.unsigned_abs().to_string();
   let sign = if v < 0 {"-"} else {""};
   let rev: String = digits.chars().rev().collect();
   format!("{}{}{}", sign, rev, digits)
}