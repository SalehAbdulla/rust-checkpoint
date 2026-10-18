



pub fn reverse_it(v: i32) -> String {
   let digits = v.unsigned_abs().to_string();
   let reversed: String = digits.chars().rev().collect();
   let sign = if v < 0 {"-"} else {""};
   format!("{}{}{}", sign, reversed, digits)
}