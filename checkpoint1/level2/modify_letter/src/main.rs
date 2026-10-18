use modify_letter::*;

fn main(){
    let res: String = remove_letter_sensitive("Saleh", 'S');
    println!("{}", res);
    // ---
    let res1: String = remove_letter_insensitive("Saleh", 's');
    println!("{}", res1);
    // ---
    let res2: String = swap_letter_case("Saleh", 'S');
    println!("{}", res2)
}

