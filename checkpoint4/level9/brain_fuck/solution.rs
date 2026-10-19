// Reference solution — copy into src/main.rs (this exercise is a binary).

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 1 {
        return;
    }

    let code: Vec<char> = args[0].chars().collect();
    let mut tape = [0u8; 2048];
    let mut ptr = 0usize;
    let mut pc = 0usize;

    while pc < code.len() {
        match code[pc] {
            '>' => ptr += 1,
            '<' => ptr -= 1,
            '+' => tape[ptr] = tape[ptr].wrapping_add(1),
            '-' => tape[ptr] = tape[ptr].wrapping_sub(1),
            '.' => print!("{}", tape[ptr] as char),
            '[' => {
                if tape[ptr] == 0 {
                    let mut depth = 1;
                    while depth > 0 {
                        pc += 1;
                        depth += match code[pc] {
                            '[' => 1,
                            ']' => -1,
                            _ => 0,
                        };
                    }
                }
            }
            ']' => {
                if tape[ptr] != 0 {
                    let mut depth = 1;
                    while depth > 0 {
                        pc -= 1;
                        depth += match code[pc] {
                            ']' => 1,
                            '[' => -1,
                            _ => 0,
                        };
                    }
                }
            }
            _ => {}
        }
        pc += 1;
    }
}
