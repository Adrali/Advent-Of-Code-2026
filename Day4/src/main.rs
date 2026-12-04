use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args().nth(1).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Usage: day1 <chemin-vers-le-fichier-txt>",
        )
    })?;

    let file = File::open(path)?;
    let reader: BufReader<File> = BufReader::new(file);
    let mut total_instruction = 0;
    let mut one_line = String::new();
    for line in reader.lines() {
        let _line = line?;
        total_instruction += get_instruction_count(&_line);
        one_line += &_line;
    }
    println!("Total instruction count: {}", total_instruction);
    let one_line_total_instruction = get_instruction_count(&one_line);
    println!(
        "One line total instruction count: {}",
        one_line_total_instruction
    );
    Ok(())
}

fn get_instruction_count(bar_code: &str) -> usize {
    let size = bar_code.len();
    for instruction_size in 1..size {
        let mut char_map: HashMap<usize, char> = HashMap::new();
        let mut success = true;
        for (index, char) in bar_code.chars().enumerate() {
            let instruction_position = (index + 1) % instruction_size;
            if char != '?' {
                match char_map.get(&instruction_position) {
                    Some(c) => {
                        if *c != char {
                            success = false;
                            break;
                        }
                    }
                    None => {
                        char_map.insert(instruction_position, char);
                    }
                }
            }
        }
        if success {
            return instruction_size;
        }
    }
    size
}

#[cfg(test)]
mod tests {
    use super::get_instruction_count;

    #[test]
    fn counts_instructions_for_bar_codes() {
        assert_eq!(get_instruction_count("rgbrgbrgbr"), 3);
        assert_eq!(get_instruction_count("?rv"), 2);
        assert_eq!(get_instruction_count("o??v???y"), 5);
        assert_eq!(get_instruction_count("??bg?v??"), 4);
        assert_eq!(get_instruction_count("??b?????"), 1);
    }
}
