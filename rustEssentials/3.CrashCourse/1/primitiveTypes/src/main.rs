// int, float, bool, char

// Integer
// Rust has signed (+ & -) and unsigned
// Different sizes
// i8, i16, i32, i64, i128: Signed integer
// u8, u16, u32, u64, u128: Unsigned integer

fn main() {
    let x: i32 = -42; // only negative
    let y: u64 = 100; // only positive

    println!("Signed Integer: {}", x);
    println!("Unsigned Integer: {}", y);

    // ============= [Floating Point Types]
    let pi: f64 = 3.14;
    println!("{}", pi);

    // ============= [Boolean]
    let is_snowing: bool = true;
    println!("Is it snowing? {}", is_snowing);

    // ============= [Character]
    let letter: char = 'a';
    println!("First Letter is ");

    
}
