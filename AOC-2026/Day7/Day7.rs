mod file_reader;

use std::collections::HashMap;
use std::io;
use std::path::Path;

fn parse_coordinates(text: &str) -> (i64, i64) {
    let (x, y) = text.split_once(',').expect("Expected x,y coordinates");
    (
        x.parse().expect("Invalid x coordinate"),
        y.parse().expect("Invalid y coordinate"),
    )
}

fn find_shovel(input_list: &[String]) -> Option<(i64, i64)> {
    let mut known: HashMap<String, (i64, i64)> = HashMap::new();

    loop {
        let mut progress = false;

        // Keep every instruction: a location can have more than one rule.
        for line in input_list {
            if line.is_empty() {
                continue;
            }

            let words: Vec<&str> = line.split_whitespace().collect();
            let name = words[0];

            if known.contains_key(name) {
                continue;
            }

            let mut result = None;

            if words[2] == "at" {
                result = Some(parse_coordinates(words[3]));
            } else if words[2] == "between" {
                let first = known.get(words[3]);
                let second = known.get(words[5]);

                if let (Some(a), Some(b)) = (first, second) {
                    let sum_x = a.0 + b.0;
                    let sum_y = a.1 + b.1;

                    assert!(sum_x % 2 == 0 && sum_y % 2 == 0,
                        "Fractional midpoint for {}", name);
                    result = Some((sum_x / 2, sum_y / 2));
                }
            } else {
                let offset = parse_coordinates(words[2]);

                if let Some(base) = known.get(words[4]) {
                    result = Some((base.0 + offset.0, base.1 + offset.1));
                }
            }

            if let Some(position) = result {
                known.insert(name.to_string(), position);
                progress = true;
            }
        }

        if let Some(&position) = known.get("SHOVEL") {
            return Some(position);
        }

        if !progress {
            return None;
        }
    }
}

fn find_x(input_list: &[String]) -> Option<(f64, f64)> {
    let rules: Vec<Vec<&str>> = input_list.iter()
        .filter(|line| !line.is_empty())
        .map(|line| line.split_whitespace().collect())
        .collect();
    let mut names = Vec::new();

    for words in &rules {
        let mut referenced = vec![words[0]];
        if words[2] == "between" {
            referenced.push(words[3]);
            referenced.push(words[5]);
        } else if words[2] != "at" {
            referenced.push(words[4]);
        }
        for name in referenced {
            if !names.contains(&name) {
                names.push(name);
            }
        }
    }

    if !names.contains(&"X") {
        return None;
    }
    names.sort();
    names.retain(|&name| name != "X");
    names.push("X"); // Eliminate every other variable before X.

    let count = names.len();
    let mut ids = HashMap::new();
    for i in 0..count {
        ids.insert(names[i], i);
    }
    let mut pivots: Vec<Option<Vec<f64>>> = vec![None; count];
    let epsilon = 1e-9;

    for words in rules {
        // Location coefficients, then the x and y right-hand sides.
        let mut row = vec![0.0; count + 2];
        row[ids[words[0]]] += 1.0;

        if words[2] == "at" {
            let (x, y) = parse_coordinates(words[3]);
            row[count] = x as f64;
            row[count + 1] = y as f64;
        } else if words[2] == "between" {
            row[ids[words[0]]] += 1.0;
            row[ids[words[3]]] -= 1.0;
            row[ids[words[5]]] -= 1.0;
        } else {
            let (x, y) = parse_coordinates(words[2]);
            row[ids[words[4]]] -= 1.0;
            row[count] = x as f64;
            row[count + 1] = y as f64;
        }

        let mut saved = false;
        for column in 0..count {
            let factor = row[column];
            if factor.abs() < epsilon {
                row[column] = 0.0;
                continue;
            }

            if let Some(pivot) = &pivots[column] {
                for j in column..count + 2 {
                    row[j] -= factor * pivot[j];
                }
                row[column] = 0.0;
            } else {
                for j in column..count + 2 {
                    row[j] /= factor;
                }
                pivots[column] = Some(row.clone());
                saved = true;
                break;
            }
        }

        if !saved && (row[count].abs() > epsilon || row[count + 1].abs() > epsilon) {
            return None; // Contradictory equations.
        }
    }

    let answer = pivots[count - 1].as_ref()?;
    Some((answer[count], answer[count + 1]))
}


fn main() -> io::Result<()> {
    let input_path = Path::new(file!()).with_file_name("inputs.txt");
    let input_list = file_reader::input_reader(input_path)?;

    // Part 1
    let position = find_shovel(&input_list).ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData,
            "Cannot resolve SHOVEL from the available instructions")
    })?;

    println!("{},{}", position.0, position.1);

    let position = find_x(&input_list).expect("Could not resolve X");
    println!("{},{}", position.0, position.1);

    Ok(())
}
