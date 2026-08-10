

fn main() {

    let numbers: [i32; 5] = [1, 2, 3, 4, 5];
    println!("Number Array: {:?}", numbers);

    // let mix = [1, 2, "apple", true];
    // println!(mix);

    let fruits: [&str; 3] = ["Apple", "Banana", "Orange"];
    
    println!("Fruits 1 : {:?}", fruits[0]);
    println!("Fruits 2 : {:?}", fruits[1]);
    println!("Fruits 3 : {:?}", fruits[2]);

    // Tuples
    let human: (String, i32, bool) = ("Alice".to_string(), 30, false);
    println!("Human Tuple: {:?}", human);

    let my_mix_tuple = ("Saleh", 23, true, [1,2 ,3, 4, 5]);
    println!("My mix tuple: {:?}", my_mix_tuple);
    

    // Slices: dynamic sequence of elements [1, 2, 3, 4, ....]
    let number_slices:&[i32] = &[1, 2, 3, 4, 5];
    println!("Number Slice: {:?}", number_slices);

    let animal_slices = ["cat", "dog"];
    println!("animals: {:?}", animal_slices);


    

}   
