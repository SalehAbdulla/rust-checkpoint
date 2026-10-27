pub fn scytale_decoder(s: String, letters_per_turn: usize) -> Option<String> {

    if s.is_empty() || letters_per_turn == 0 {
        return None;
    }

    let rows = s.len().div_ceil(letters_per_turn);
    let chars: Vec<char> = s.chars().collect();

    let mut out = String::new();

    for col in 0..letters_per_turn {
        for row in 0..rows {
            if let Some(&c) = chars.get(row * letters_per_turn + col) {
                out.push(c);
            } 
        }
    }


    Some(out)
}
