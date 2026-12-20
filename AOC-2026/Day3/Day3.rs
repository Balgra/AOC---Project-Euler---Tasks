mod file_reader;

use std::io;
use std::path::Path;

fn main() -> io::Result<()> {
    let input_path = Path::new(file!()).with_file_name("inputs.txt");
    let input_list = file_reader::input_reader(input_path)?;
    let grid: Vec<Vec<char>> = input_list.iter().map(|line| line.chars().collect()).collect();

    let rows = grid.len();
    let cols = grid.first().map_or(0, |row| row.len());

    let mut total = 0usize;

    for r in 0..rows {
        for c in 0..cols {

            if grid[r][c] != '#' {
                continue;
            }

            let max_s = (rows - 1 - r).min(cols - 1 - c);

            for s in 1..=max_s {

                if grid[r][c + s] == '#'
                    && grid[r + s][c] == '#'
                    && grid[r + s][c + s] == '#'
                {
                    total += 1;
                }
            }
        }
    }

    println!("{}", total);

// Part 2

    let mut total = 0usize;

    for r in 0..rows {
        for c in 0..cols {

            if grid[r][c] != '#' {
                continue;
            }

            // Start at the topmost corner (top-left for grid-aligned squares).
            for dr in 0..=c.min(rows - 1 - r) {

                let max_dc = (cols - 1 - c).min(rows - 1 - r - dr);

                for dc in 1..=max_dc {

                    if grid[r + dr][c + dc] == '#'
                        && grid[r + dc][c - dr] == '#'
                        && grid[r + dr + dc][c - dr + dc] == '#'
                    {
                        total += 1;
                    }
                }
            }
        }
    }

    println!("{}", total);

    Ok(())
}
