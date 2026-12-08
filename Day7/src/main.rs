mod parser;
mod part1;
mod part2;

#[cfg(test)]
mod tests;

use part2::get_position_of_part_2;
use std::env;
use std::error::Error;
use std::fs::File;
use std::io::BufReader;

fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args().nth(1).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Usage: day1 <chemin-vers-le-fichier-txt>",
        )
    })?;

    let file = File::open(&path)?;
    let reader = BufReader::new(file);

    let object_position = get_position_of_part_2(reader, "X")?;
    println!("X position: {:?}", object_position);

    Ok(())
}
