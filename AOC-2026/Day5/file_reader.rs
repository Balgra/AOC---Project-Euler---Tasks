use std::fs;
use std::io;
use std::path::Path;

pub fn input_reader(path: impl AsRef<Path>) -> io::Result<Vec<String>> {
    let content = fs::read_to_string(path)?;
    Ok(content.lines().map(|line| line.trim().to_owned()).collect())
}
