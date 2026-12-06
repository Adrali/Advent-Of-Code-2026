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

fn part_1<R: BufRead>(reader: R) -> Result<u32, Box<dyn Error>> {
    let mut connexions: HashMap<u32, HashSet<u32>> = HashMap::new();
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
    let mut node_to_remove: Vec<u32> = connexions
        .iter()
        .filter(|(_, connected_lights)| connected_lights.len() == 2 || connected_lights.len() == 1)
        .map(|(&light, _)| light)
        .collect();
    while connexions.len() > 1 && !node_to_remove.is_empty() {
        let mut new_node_to_remove: Vec<u32> = Vec::new();
        for light in node_to_remove {
            if let Some(connected_lights) = connexions.remove(&light) {
                for connected_light in connected_lights {
                    new_node_to_remove.push(connected_light);
                }
            }
        }
        println!("Connexions: {:?}", connexions.len());
        node_to_remove = new_node_to_remove;
    }
    if connexions.is_empty() {
        return Err("No lights left after processing".into());
    }
    Ok(*connexions.keys().next().unwrap())
}

#[cfg(test)]
mod tests {
    use super::part_1;
    use std::io::Cursor;

    #[test]
    fn part_1_returns_six_for_example() {
        let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";
        assert_eq!(part_1(Cursor::new(input)).unwrap(), 6);
    }
}
