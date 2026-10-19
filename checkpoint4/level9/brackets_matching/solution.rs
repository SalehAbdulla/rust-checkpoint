// Reference solution — copy into src/main.rs (this exercise is a binary).

fn main() {
    for arg in std::env::args().skip(1) {
        let mut stack = Vec::new();
        let mut ok = true;

        for c in arg.chars() {
            match c {
                '(' => stack.push(')'),
                '[' => stack.push(']'),
                '{' => stack.push('}'),
                ')' | ']' | '}' => {
                    if stack.pop() != Some(c) {
                        ok = false;
                        break;
                    }
                }
                _ => {}
            }
        }

        if ok && stack.is_empty() {
            println!("OK");
        } else {
            println!("Error");
        }
    }
}
