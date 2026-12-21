mod file_reader;

use std::collections::VecDeque;
use std::io;
use std::path::Path;

fn build_connections(input_list: &[String]) -> Vec<Vec<usize>> {
    let mut connections: Vec<Vec<usize>> = Vec::new();

    for line in input_list {
        if line.is_empty() {
            continue;
        }

        let (left, right) = line.split_once('-').expect("Expected ID-neighbors");
        let light: usize = left.trim().parse().expect("Invalid light ID");

        for number in right.split(',') {
            let neighbor: usize = number.trim().parse().expect("Invalid neighbor ID");

            // Grow the vector so both IDs can be used as indexes.
            let needed_size = light.max(neighbor) + 1;
            if connections.len() < needed_size {
                connections.resize(needed_size, Vec::new());
            }

            if !connections[light].contains(&neighbor) {
                connections[light].push(neighbor);
                connections[neighbor].push(light);
            }
        }
    }

    connections
}

fn calculate_distances(connections: &[Vec<usize>], start: usize) -> Vec<usize> {
    // MAX means this light has not been reached yet.
    let mut distances = vec![usize::MAX; connections.len()];
    let mut waiting = VecDeque::new();

    distances[start] = 0;
    waiting.push_back(start);

    while let Some(light) = waiting.pop_front() {
        for &neighbor in &connections[light] {
            if distances[neighbor] == usize::MAX {
                distances[neighbor] = distances[light] + 1;
                waiting.push_back(neighbor);
            }
        }
    }

    distances
}

fn find_center(connections: &[Vec<usize>]) -> Option<usize> {
    let mut corners = Vec::new();

    for light in 0..connections.len() {
        if connections[light].len() == 2 {
            corners.push(light);
        }
    }

    if corners.len() != 4 {
        return None;
    }

    let mut corner_distances = Vec::new();
    for corner in corners {
        corner_distances.push(calculate_distances(connections, corner));
    }

    let mut centers = Vec::new();

    for light in 0..connections.len() {
        let distance = corner_distances[0][light];

        if distance != usize::MAX
            && corner_distances[1][light] == distance
            && corner_distances[2][light] == distance
            && corner_distances[3][light] == distance
        {
            centers.push(light);
        }
    }

    if centers.len() == 1 {
        return Some(centers[0]);
    }

    None
}

fn find_position(connections: &[Vec<usize>]) -> (i64, i64) {
    let mut corners = Vec::new();
    for light in 0..connections.len() {
        if connections[light].len() == 2 {
            corners.push(light);
        }
    }

    let origin = corners[0];
    let from_origin = calculate_distances(connections, origin);
    let mut adjacent = origin;
    let mut side_length = usize::MAX;

    for corner in corners {
        if corner != origin && from_origin[corner] < side_length {
            adjacent = corner;
            side_length = from_origin[corner];
        }
    }
    let from_adjacent = calculate_distances(connections, adjacent);

    // We only need coordinates for these four lights.
    let ids = [1, 2, 3, 2026];
    let mut positions = [(0i64, 0i64); 4];
    for i in 0..4 {
        let light = ids[i];
        let distance = from_origin[light] as i64;
        let x = (distance - from_adjacent[light] as i64 + side_length as i64) / 2;
        positions[i] = (x, distance - x);
    }

    // Try swapping axes, then reversing each axis.
    for swap in [false, true] {
        for x_sign in [-1, 1] {
            for y_sign in [-1, 1] {
                let mut oriented = positions;
                for point in &mut oriented {
                    let (mut x, mut y) = *point;
                    if swap {
                        (x, y) = (y, x);
                    }
                    *point = (x * x_sign, y * y_sign);
                }

                // Shift all four lights so light 1 lands at (47, 30).
                let offset_x = 47 - oriented[0].0;
                let offset_y = 30 - oriented[0].1;
                for point in &mut oriented {
                    point.0 += offset_x;
                    point.1 += offset_y;
                }

                if oriented[1] == (29, 59) && oriented[2] == (56, 35) {
                    return oriented[3];
                }
            }
        }
    }

    panic!("No orientation matches the three anchors");
}

fn main() -> io::Result<()> {
    let input_path = Path::new(file!()).with_file_name("inputs.txt");
    let input_list = file_reader::input_reader(input_path)?;

    // Part 1
    let connections = build_connections(&input_list);
    let center = find_center(&connections).ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "Expected a grid with four corners and one center")
    })?;

    println!("{}", center);

    // Part 2
    let position = find_position(&connections);

    println!("Part 2: {},{}", position.0, position.1);

    Ok(())
}

