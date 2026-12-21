mod file_reader;

use std::collections::HashSet;
use std::io;
use std::path::Path;

fn apply_button(value: u128, button: &str) -> u128 {
    let button = button.trim_start_matches('[').trim_end_matches(']');

    if button == "bksp" {
        return value / 10;
    }

    if button == "oct" {
        let octal_digits = format!("{:o}", value);
        return octal_digits.parse().expect("Octal digits must fit in u128");
    }

    if let Some(number) = button.strip_prefix('*') {
        let multiplier: u128 = number.parse().expect("Invalid multiplier");
        return value * multiplier;
    }

    if let Some(number) = button.strip_prefix('/') {
        let divisor: u128 = number.parse().expect("Invalid divisor");
        return value / divisor;
    }

    if let Some((from, to)) = button.split_once("->") {
        let replaced = value.to_string().replace(from, to);
        return replaced.parse().expect("Invalid replacement result");
    }

    let appended = format!("{}{}", value, button);
    appended.parse().expect("Invalid appended result")
}

fn reachable_numbers(buttons: &[&str], max_presses: usize) -> HashSet<u128> {
    let mut current = HashSet::new();
    current.insert(0);

    let mut all_reachable = current.clone();

    for _ in 0..max_presses {
        let mut next = HashSet::new();

        for &value in &current {
            for &button in buttons {
                let result = apply_button(value, button);
                next.insert(result);
                all_reachable.insert(result);
            }
        }

        current = next;
    }

    all_reachable
}

fn reachable_four_digits(buttons: &[&str]) -> HashSet<u128> {
    let mut discovered = HashSet::new();
    let mut waiting = Vec::new();

    discovered.insert(0);
    waiting.push(0);

    while let Some(value) = waiting.pop() {
        for &button in buttons {
            let result = apply_button(value, button);

            if result > 9999 {
                continue;
            }

            if !discovered.contains(&result) {
                discovered.insert(result);
                waiting.push(result);
            }
        }
    }

    discovered
}

fn main() -> io::Result<()> {
    let input_path = Path::new(file!()).with_file_name("inputs.txt");
    let input_list = file_reader::input_reader(input_path)?;

    // Part 1
    let input = input_list.join(" ");
    let buttons: Vec<&str> = input.split_whitespace().collect();
    let all_reachable = reachable_numbers(&buttons, 3);

    let mut sum = 0u128;
    for value in &all_reachable {
        
        sum += value;

    }
    println!("{}", sum);

    // Part 2: start your solution here.

    let all_reachable = reachable_four_digits(&buttons);

    let total: u128 = all_reachable.iter().sum();

    println!("{}", total);

    Ok(())
}