// Reference solution — copy into src/lib.rs.

pub fn scytale_decoder(s: String, letters_per_turn: usize) -> Option<String> {
    if s.is_empty() || letters_per_turn == 0 {
        return None;
    }
    
    let chars: Vec<char> = s.chars().collect();

    let rows = chars.len().div_ceil(letters_per_turn);

    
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
