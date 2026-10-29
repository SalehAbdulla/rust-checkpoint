fn under_1000(n: u64) -> String {
    const ONES: [&str; 20] = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen",
        "nineteen",
    ];
    const TENS: [&str; 10] = [
        "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
    ];

    if n < 20 {
        return format!("{}", ONES[n as usize]);
    } 

    else if n < 100 {
        match n % 10 {
            0 => return format!("{}", TENS[(n / 10) as usize]),
            o => return format!("{}-{}", TENS[(n / 10) as usize], ONES[o as usize]),
        }
    } 

    else if n % 100 == 0 {
        return format!("{} hundred", ONES[(n / 100) as usize]);
    } 
    
    else {
        return format!("{} hundred {}", ONES[(n / 100) as usize], under_1000(n % 100));
    }
}

pub fn negative_spell(n: i64) -> String {
    if n > 0 {
        return format!("error: positive number");
    }
    
    let n = n.unsigned_abs();
    if n == 0 {
        return format!("zero");
    }

    let mut parts: Vec<String> = Vec::new();

    if n >= 1_000_000 {
        parts.push(format!("{} million", under_1000(n / 1_000_000)));
    }

    if (n / 1_000) % 1_000 != 0 {
        parts.push(format!("{} thousand", under_1000((n / 1_000) % 1_000)));
    }

    if n % 1_000 != 0 {
        parts.push(format!("{}", under_1000(n % 1_000)));
    }

    format!("minus {}", parts.join(" "))
}