mod file_reader;

use std::io;
use std::path::Path;

// Directions: up, right, down, left.
const DIRECTIONS: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];

fn connects(tile: char, direction: usize) -> bool {
    match direction {
        0 => matches!(tile, '|' | 'L' | 'J'),
        1 => matches!(tile, '-' | 'F' | 'L'),
        2 => matches!(tile, '|' | 'F' | '7'),
        3 => matches!(tile, '-' | '7' | 'J'),
        _ => false,
    }
}

fn fits(tile: char, r: usize, c: usize, possibilities: &[Vec<Vec<char>>]) -> bool {
    let rows = possibilities.len() as isize;
    let cols = possibilities[0].len() as isize;

    for direction in 0..4 {
        let (dr, dc) = DIRECTIONS[direction];
        let nr = r as isize + dr;
        let nc = c as isize + dc;
        let connected = connects(tile, direction);

        if nr < 0 || nc < 0 || nr >= rows || nc >= cols {
            if connected {
                return false;
            }
        } else {
            let opposite = (direction + 2) % 4;
            let compatible = possibilities[nr as usize][nc as usize].iter()
                .any(|&neighbor| connects(neighbor, opposite) == connected);
            if !compatible {
                return false;
            }
        }
    }
    true
}

fn deduce_neighbors(possibilities: &mut [Vec<Vec<char>>]) -> io::Result<()> {
    loop {
        let mut changed = false;

        for r in 0..possibilities.len() {
            for c in 0..possibilities[r].len() {
                let mut remaining = Vec::new();
                for &tile in &possibilities[r][c] {
                    if fits(tile, r, c, possibilities) {
                        remaining.push(tile);
                    }
                }

                if remaining.is_empty() {
                    return Err(io::Error::new(io::ErrorKind::InvalidData,
                        format!("No valid shape at row {}, column {}", r, c)));
                }
                if remaining.len() != possibilities[r][c].len() {
                    possibilities[r][c] = remaining;
                    changed = true;
                }
            }
        }

        if !changed {
            return Ok(());
        }
    }
}

fn root(parent: &mut [usize], mut node: usize) -> usize {
    while parent[node] != node {
        parent[node] = parent[parent[node]];
        node = parent[node];
    }
    node
}

fn prevent_small_loops(
    possibilities: &mut [Vec<Vec<char>>], trace_count: usize,
) -> io::Result<bool> {
    let rows = possibilities.len();
    let cols = possibilities[0].len();
    let mut parent: Vec<usize> = (0..rows * cols).collect();
    let mut sizes = vec![1; rows * cols];

    // Group tiles joined by connections that are already certain.
    for r in 0..rows {
        for c in 0..cols {
            for direction in [1, 2] {
                if !possibilities[r][c].iter().all(|&tile| connects(tile, direction)) {
                    continue;
                }
                let (dr, dc) = DIRECTIONS[direction];
                let nr = (r as isize + dr) as usize;
                let nc = (c as isize + dc) as usize;
                let mut a = root(&mut parent, r * cols + c);
                let mut b = root(&mut parent, nr * cols + nc);

                if a == b {
                    if sizes[a] < trace_count {
                        return Err(io::Error::new(io::ErrorKind::InvalidData,
                            "A closed loop excludes other trace tiles"));
                    }
                } else {
                    if sizes[a] < sizes[b] {
                        (a, b) = (b, a);
                    }
                    parent[b] = a;
                    sizes[a] += sizes[b];
                }
            }
        }
    }

    let mut changed = false;
    for r in 0..rows {
        for c in 0..cols {
            for direction in [1, 2] {
                let can_connect = possibilities[r][c].iter().any(|&t| connects(t, direction));
                let can_disconnect = possibilities[r][c].iter().any(|&t| !connects(t, direction));
                if !can_connect || !can_disconnect {
                    continue;
                }

                let (dr, dc) = DIRECTIONS[direction];
                let nr = (r as isize + dr) as usize;
                let nc = (c as isize + dc) as usize;
                let a = root(&mut parent, r * cols + c);
                let b = root(&mut parent, nr * cols + nc);

                // Joining two ends of the same smaller path would close it
                // before the path could visit every trace tile.
                if a == b && sizes[a] < trace_count {
                    possibilities[r][c].retain(|&t| !connects(t, direction));
                    possibilities[nr][nc].retain(|&t| !connects(t, (direction + 2) % 4));
                    if possibilities[r][c].is_empty() || possibilities[nr][nc].is_empty() {
                        return Err(io::Error::new(io::ErrorKind::InvalidData,
                            "No shape avoids a premature loop"));
                    }
                    changed = true;
                }
            }
        }
    }
    Ok(changed)
}

fn repair_single_loop(possibilities: &mut [Vec<Vec<char>>]) -> io::Result<()> {
    let trace_count = possibilities.iter().flatten().filter(|choices| choices[0] != '#').count();
    if trace_count == 0 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "The board has no traces"));
    }

    loop {
        deduce_neighbors(possibilities)?;
        if !prevent_small_loops(possibilities, trace_count)? {
            break;
        }
    }

    if possibilities.iter().flatten().any(|choices| choices.len() != 1) {
        return Err(io::Error::new(io::ErrorKind::InvalidData,
            "Some shapes remain ambiguous; this board needs additional search"));
    }
    // At this point each trace has degree two, and prevent_small_loops has
    // rejected every closed component that does not contain all traces.
    Ok(())
}

fn base_time(tile: char) -> u64 {
    match tile {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    }
}

fn print_time(possibilities: &[Vec<Vec<char>>]) -> u64 {
    let mut total = 0u64;
    for r in 0..possibilities.len() {
        for c in 0..possibilities[r].len() {
            if possibilities[r][c].len() == 1 {
                let tile = possibilities[r][c][0];
                let position_factor = 1 + r as u64 + 1000 * c as u64;
                total += base_time(tile) * position_factor;
            }
        }
    }
    total
}

fn main() -> io::Result<()> {
    let input_path = Path::new(file!()).with_file_name("inputs.txt");
    let input_list = file_reader::input_reader(input_path)?;
    let grid: Vec<Vec<char>> = input_list.iter().map(|line| line.chars().collect()).collect();
    if grid.is_empty() || grid[0].is_empty() || grid.iter().any(|row| row.len() != grid[0].len()) {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "Expected a nonempty rectangular grid"));
    }

    let mut possibilities = Vec::new();
    for row in &grid {
        let mut possible_row = Vec::new();
        for &tile in row {
            let choices = match tile {
                '.' => vec!['|', '-', 'F', '7', 'L', 'J'],
                '#' | '|' | '-' | 'F' | '7' | 'L' | 'J' => vec![tile],
                _ => return Err(io::Error::new(io::ErrorKind::InvalidData, "Unknown tile")),
            };
            possible_row.push(choices);
        }
        possibilities.push(possible_row);
    }

    // Part 1: repeat the neighboring-tile deductions shown in the example.
    deduce_neighbors(&mut possibilities)?;

    println!("{}", print_time(&possibilities));

    // Part 2: all trace tiles must form one closed loop.
    repair_single_loop(&mut possibilities)?;
    println!("{}", print_time(&possibilities));
    Ok(())
}
