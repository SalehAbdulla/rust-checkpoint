

pub fn main() {

    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 1 {
        println!("Error");
        return;
    }
    
    let mut stack: Vec<i64> = Vec::<i64>::new();
    //

    for token in args[0].split_whitespace(){
        match token {
            "+" | "-" | "*" | "/" | "%" => {
                    let (b, a) = (stack.pop(), stack.pop());
                    match (a, b) {
                        (Some(a), Some(b)) => stack.push(match token {
                            "+" => a + b,
                            "-" => a - b,
                            "*" => a * b,
                            "/" => a / b,
                            _ => a % b
                        }),
                        _ => {
                            println!("Error");
                            return;
                        }
                    }
            },
            _ => {
                match token.parse::<i64>() {
                    Ok(n) => stack.push(n),
                    Err(_) => {
                        println!("Error");
                        return;
                    }
                }
            }
        }
    }






    //
    match stack.len(){
        1 => println!("{}", stack[0]),
        _ => println!("Error"),
    }

}