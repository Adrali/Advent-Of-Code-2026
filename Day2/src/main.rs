use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args().nth(1).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Usage: day2 <chemin-vers-le-fichier-txt>",
        )
    })?;

    let char_place: HashMap<char, u64> =
        HashMap::from([('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)]);

    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut line = String::new();
    if let Some(_line) = reader.lines().next() {
        line = _line?;
    } else {
        panic!("Error while reading file")
    }
    let total_distance = get_distances(&char_place, &line);
    println!("Max distance {}", total_distance);
    let total_distance_after_reorganisation =
        get_max_distance_after_reorganisation(char_place, line);
    println!(
        "Max distance after reorganisation {}",
        total_distance_after_reorganisation
    );

    Ok(())
}

fn get_max_distance_after_reorganisation(char_place: HashMap<char, u64>, input: String) -> u64 {
    let mut total_distance: u64 = 0;
    let range_distance = char_place.len() as u64;
    let mut occurences: HashMap<char, u64> =
        HashMap::from([('r', 0), ('o', 0), ('y', 0), ('g', 0), ('b', 0), ('v', 0)]);

    for c in input.chars() {
        match char_place.get(&c) {
            Some(new_place) => {
                occurences.entry(c).and_modify(|e| *e += 1).or_insert(1);
            }
            None => println!("Char not found"),
        }
    }
    for (_c, occurence) in occurences.iter() {
        total_distance += occurence * range_distance;
    }
    total_distance -= 5;
    total_distance
}

fn get_distances(char_place: &HashMap<char, u64>, input: &String) -> u64 {
    let mut old_place = 1;
    let mut total_distance: u64 = 0;
    let range_distance = char_place.len() as u64;
    for c in input.chars() {
        match char_place.get(&c) {
            Some(new_place) => {
                if *new_place <= old_place {
                    total_distance += range_distance - old_place + *new_place;
                } else {
                    total_distance += *new_place - old_place;
                }
                old_place = *new_place
            }
            None => println!("Char not found"),
        }
    }
    total_distance
}
