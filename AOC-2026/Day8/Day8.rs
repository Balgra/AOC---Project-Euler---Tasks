
use std::io;

fn generate_password(seed: &str, start: usize, length: usize) -> String {
    let mut letters: Vec<char> = seed.chars().collect();
    let mut step = 1;

    let start_index = start - 1;
    let end_index = start_index + length;

    while letters.len() < end_index {
        let extra: Vec<char> = letters[step - 1..2 * step - 1]
            .iter()
            .rev()
            .copied()
            .collect();

        letters.extend(extra);
        step += 1;
    }

    letters[start_index..end_index].iter().collect()
}


fn length_after(seed_length: u128, step: u128) -> u128 {
    seed_length + step * (step + 1) / 2
}

fn character_at(seed: &[char], mut position: u128) -> char {
    let seed_length = seed.len() as u128;

    while position >= seed_length {
    
        let mut low = 1u128;
        let mut high = 1u128;
        while length_after(seed_length, high) <= position {
            high *= 2;
        }

       while low < high {
            let middle = low + (high - low) / 2;
            if length_after(seed_length, middle) > position {
                high = middle;
            } else {
                low = middle + 1;
            }
        }

        let step = low;
        let previous_length = length_after(seed_length, step - 1);
        let offset = position - previous_length;

       position = 2 * (step - 1) - offset;
    }

    seed[position as usize]
}

fn generate_password_fast(seed: &str, start: u128, length: usize) -> String {
    let seed: Vec<char> = seed.chars().collect();
    assert!(start >= 1, "Password start must be at least one");
    assert!(seed.len() >= 2, "The extension needs at least two seed characters");

    let mut password = String::new();
    for offset in 0..length {
        let position = start - 1 + offset as u128;
        password.push(character_at(&seed, position));
    }
    password
}

fn main() -> io::Result<()> {
    let seed = "qkbfmvhp";
    let start = 1453usize;
    let length = 16;

    // Part 1
    println!("{}", generate_password(seed, start, length));

    // Part 2
    let updated_start = start as u128 + 100_000_000_000_000;
    println!("{}", generate_password_fast(seed, updated_start, length));

    Ok(())
}
