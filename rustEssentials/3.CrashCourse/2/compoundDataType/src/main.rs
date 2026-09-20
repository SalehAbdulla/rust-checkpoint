
fn main() {
    let numbers: [i32; 5] = [1, 2, 3, 4, 5];
    println!("{:?}", numbers);

    let fruits: [&str; 3] = ["apple", "banana", "orange"];
    println!("{:?}", fruits[0]);
    println!("{:?}", fruits[1]);
    println!("{:?}", fruits[2]);

    let human: (&str, i32, bool) = ("Saleh", 27, true);
    println!("{:?}", human);
}
// 31:59