mod file_reader;

use std::io;
use std::path::Path;

fn color_position(color: char) -> usize {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unknown color: {}", color),
    }
}

fn main() -> io::Result<()> {
    let input_path = Path::new(file!()).with_file_name("inputs.txt");
    let input_list = file_reader::input_reader(input_path)?;

    let mut current = 0;
    let mut total = 0;

    for line in &input_list {
        for color in line.chars() {
            let target = color_position(color);
            let mut distance = (target + 6 - current) % 6;

            if distance == 0 {
                distance = 6;
            }

            total += distance;
            current = target;
        }
    }

    println!("{}", total);


// Part 2
    let mut counts = [0usize; 6];

    for line in &input_list {
        for color in line.chars() {
            counts[color_position(color)] += 1;
        }
    }

    // Have order r v g y o b to maximize distance even between colors
    let order = [0usize, 5, 4, 3, 2, 1];

    let mut current = 0usize;
    let mut total = 0usize;

    for target in order {
        for _ in 0..counts[target] {

            let mut distance = (target + 6 - current) % 6;

            if distance == 0 {
                distance = 6;
            }

            total += distance;
            current = target;
        }
    }

    println!("{}",total);
    Ok(())
}