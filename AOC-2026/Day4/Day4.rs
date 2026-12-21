mod file_reader;

use std::io;
use std::path::Path;

fn minimum_instructions(barcode: &str) -> usize 
{
    let colors: Vec<char> = barcode.chars().collect();

    for length in 1..=colors.len() 
    {
        let mut instructions = vec!['?'; length];
        let mut valid = true;

        for position in 0..colors.len() 
        {
            let color = colors[position];

            if color == '?' 
            {
                continue;
            }

            let slot = position % length;

            if instructions[slot] == '?' 
            {
                instructions[slot] = color;
            } 
            else 
                if instructions[slot] != color 
                {
                    valid = false;
                    break;
                }
        }

        if valid 
        {
            return length;
        }
    }

    colors.len()
}

fn main() -> io::Result<()> 
{
    let input_path = Path::new(file!()).with_file_name("inputs.txt");
    let input_list = file_reader::input_reader(input_path)?;

    let mut total = 0usize;

    for barcode in &input_list 
    {

        total += minimum_instructions(barcode);
    }

    println!("{}", total);


    let full_barcode = input_list.join("");
    let part_two = minimum_instructions(&full_barcode);

    println!("{}", part_two);

    Ok(())
}
