// 4 ifs
pub fn under_1000(n: u64) -> String {
    
    const ONES: [&str; 20] = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", 
        "ten", "eleven", "twelve", "thirteen", "fourteen" ,"fifteen", "sixteen", "seventeen", "eighteen", 
        "nineteen", 
    ];
    
    const TENS: [&str; 10] = [
        "", "", "twenty", "thirty", "fourty", 
        "fifty", "sixty", "seventy", "eighty", "ninty", 
    ];

    if n < 20 {
        format!("{}", ONES[n as usize])
    }

    else if n < 100 {
        match n % 10 {
            0 => format!("{}", TENS[(n / 10) as usize]),
            o => format!("{}-{}", TENS[(n / 10) as usize], ONES[o as usize]),
        }
    }
    // fifty-five 55
    else if n % 100 == 0 { // here
        format!("{} hundard", ONES[(n / 100) as usize]) 
    }

    else {  // here
        format!("{} hundred {}", ONES[(n / 100) as usize], under_1000(n % 100))
    }

}

// 3 ifs
pub fn negative_spell(n: i64) -> String {

    if n > 0 {
        return "error: positive number".to_string();
    }
    
    let n = n.unsigned_abs();
    if n == 0 {
        return "zero".to_string();
    }

    let mut parts: Vec<String> = Vec::new();

    // Million
    if n >= 1_000_000 {
        parts.push(format!("{} million", under_1000(n / 1_000_000)));
    }
    // Thousand
    if (n / 1_000) % 1000 != 0 {
        parts.push(format!("{} thousand", under_1000((n / 1_000) % 1000)))
    }
    // Under Thousand
    if n % 1000 != 0 {
        parts.push(format!("{}", under_1000(n % 1_000))) // here
    }

    format!("minus {}", parts.join(" "))
}