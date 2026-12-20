mod file_reader;

use std::io;
use std::path::Path;

fn main() -> io::Result<()> {
    let input_path = Path::new(file!()).with_file_name("inputs.txt");
    let input_list = file_reader::input_reader(input_path)?;

    // Part 1: start your solution here.
    for line in &input_list {
        println!("{}", line);
    }

    // Part 2: start your solution here.

    Ok(())
}
