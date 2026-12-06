use std::collections::{HashMap, HashSet, VecDeque};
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
    let result = part_1(reader)?;
    println!("Part 1 result: {:?}", result);
    Ok(())
}

fn part_1<R: BufRead>(reader: R) -> Result<Vec<u32>, Box<dyn Error>> {
    let mut connexions: HashMap<u32, HashSet<u32>> = HashMap::new();
    let mut light_with_4_connections: Vec<u32> = Vec::new();
    for line in reader.lines() {
        let line = line?;
        let main_parts: Vec<&str> = line.split("-").collect();
        let main_light = main_parts[0].parse::<u32>()?;
        let connected_lights = main_parts[1]
            .split(",")
            .map(|s| s.trim().parse::<u32>())
            .collect::<Result<HashSet<u32>, _>>()?;
        connexions.insert(main_light, connected_lights.clone());
        for connected_light in connected_lights {
            connexions
                .entry(connected_light)
                .or_insert_with(HashSet::new)
                .insert(main_light);
        }
    }
    for (light, connected_lights) in &connexions {
        println!("Light {} is connected to {:?}", light, connected_lights);
        if connected_lights.len() == 4 {
            light_with_4_connections.push(*light);
        }
    }
    Ok(light_with_4_connections)
}

#[cfg(test)]
mod tests {
    use super::part_1;
    use std::io::Cursor;

    #[test]
    fn part_1_returns_six_for_example() {
        let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";
        assert_eq!(part_1(Cursor::new(input)).unwrap(), vec![6]);
    }
}
