use regex::Regex;
use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(Debug, PartialEq)]
enum PositionReference {
    Set(i32, i32),
    Relative(String, i32, i32),
    Between(String, String),
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args().nth(1).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Usage: day1 <chemin-vers-le-fichier-txt>",
        )
    })?;

    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let shovel_position = part_1(reader)?;
    println!("SHOVEL position: {:?}", shovel_position);
    Ok(())
}

fn part_1(reader: impl BufRead) -> Result<(i32, i32), Box<dyn Error>> {
    let mut id_and_reference: HashMap<String, PositionReference> = HashMap::new();
    for line in reader.lines() {
        let _line = line?;
        let (id, operation) = get_id_and_operation(_line);
        id_and_reference.insert(id, operation);
    }
    let position_to_find = id_and_reference.get("SHOVEL").ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "No origin found in the input file",
        )
    })?;
    let mut position_map: HashMap<String, (i32, i32)> = HashMap::new();
    let mut positions_to_resolve: Vec<String> = vec!["SHOVEL".to_string()];
    let mut positions_to_check_dependencies: Vec<String> = vec!["SHOVEL".to_string()];
    while positions_to_check_dependencies.is_empty() == false {
        let current_id = positions_to_check_dependencies.pop().unwrap();
        let current_position_reference = id_and_reference.get(&current_id).ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("No position reference found for id: {}", current_id),
            )
        })?;
        if let Some(dependencies) = get_dependency_to_resolve(current_position_reference) {
            for dependency in dependencies {
                if !position_map.contains_key(&dependency) {
                    positions_to_resolve.push(dependency.clone());
                    positions_to_check_dependencies.push(dependency);
                }
            }
        }
    }
    for position_to_resolve in positions_to_resolve.into_iter().rev() {
        let position_reference = id_and_reference.get(&position_to_resolve).unwrap();
        let position = get_position(position_reference, &position_map).unwrap();
        position_map.insert(position_to_resolve, position);
    }
    let shovel_position = position_map.get("SHOVEL").ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "No position found for SHOVEL",
        )
    })?;
    Ok(*shovel_position)
}

fn get_id_and_operation(line: String) -> (String, PositionReference) {
    if let Some((id, reference)) = is_between(&line) {
        return (id, reference);
    }
    if let Some((id, reference)) = is_at(&line) {
        return (id, reference);
    }
    if let Some((id, reference)) = is_relative(&line) {
        return (id, reference);
    }
    panic!("Invalid line: {}", line);
}

fn is_between(texte: &str) -> Option<(String, PositionReference)> {
    let regex = Regex::new(r"^([A-Z]+) is between ([A-Z]+) and ([A-Z]+)$").expect("regex valide");
    let captures = regex.captures(texte)?;

    Some((
        captures[1].to_string(),
        PositionReference::Between(captures[2].to_string(), captures[3].to_string()),
    ))
}

fn is_at(texte: &str) -> Option<(String, PositionReference)> {
    let regex =
        Regex::new(r"^([A-Z]+) is at ([+-]?[0-9]+),\s*([+-]?[0-9]+)$").expect("regex valide");
    let captures = regex.captures(texte)?;

    Some((
        captures[1].to_string(),
        PositionReference::Set(captures[2].parse().ok()?, captures[3].parse().ok()?),
    ))
}

fn is_relative(texte: &str) -> Option<(String, PositionReference)> {
    let regex = Regex::new(r"^([A-Z]+) is ([+-]?[0-9]+),\s*([+-]?[0-9]+) from ([A-Z]+)$")
        .expect("regex valide");
    let captures = regex.captures(texte)?;

    Some((
        captures[1].to_string(),
        PositionReference::Relative(
            captures[4].to_string(),
            captures[2].parse().ok()?,
            captures[3].parse().ok()?,
        ),
    ))
}

fn get_dependency_to_resolve(position_reference: &PositionReference) -> Option<Vec<String>> {
    match position_reference {
        PositionReference::Set(_, _) => None,
        PositionReference::Relative(id, _, _) => Some(vec![id.clone()]),
        PositionReference::Between(id1, id2) => Some(vec![id1.clone(), id2.clone()]), // or [id2.clone()], depending on your logic
    }
}

fn get_position(
    position_reference: &PositionReference,
    position_map: &HashMap<String, (i32, i32)>,
) -> Option<(i32, i32)> {
    match position_reference {
        PositionReference::Set(x, y) => Some((*x, *y)),
        PositionReference::Relative(id, dx, dy) => {
            if let Some((x, y)) = position_map.get(id) {
                Some((x + dx, y + dy))
            } else {
                panic!("Dependency not resolved for id: {}", id);
            }
        }
        PositionReference::Between(id1, id2) => {
            if let (Some((x1, y1)), Some((x2, y2))) = (position_map.get(id1), position_map.get(id2))
            {
                Some(((x1 + x2) / 2, (y1 + y2) / 2))
            } else {
                panic!("Dependency not resolved for ids: {}, {}", id1, id2);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn runs_part_one_with_sample_instructions() {
        let instructions = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

        let result = part_1(Cursor::new(instructions)).unwrap();
        println!("SHOVEL position: {result:?} (expected: (10185, 13797))");
    }

    #[test]
    fn parse_is_at_instructions() {
        assert_eq!(
            is_at("A is at 10606,13707"),
            Some(("A".to_string(), PositionReference::Set(10606, 13707)))
        );
        assert_eq!(
            is_at("E is at 10379,13888"),
            Some(("E".to_string(), PositionReference::Set(10379, 13888)))
        );
        assert_eq!(
            is_at("F is at 9960,13817"),
            Some(("F".to_string(), PositionReference::Set(9960, 13817)))
        );
    }

    #[test]
    fn parse_is_relative_instructions() {
        assert_eq!(
            is_relative("B is +17,-161 from A"),
            Some((
                "B".to_string(),
                PositionReference::Relative("A".to_string(), 17, -161),
            ))
        );
        assert_eq!(
            is_relative("C is -91,+60 from D"),
            Some((
                "C".to_string(),
                PositionReference::Relative("D".to_string(), -91, 60),
            ))
        );
        assert_eq!(
            is_relative("G is +0,-0 from H"),
            Some((
                "G".to_string(),
                PositionReference::Relative("H".to_string(), 0, 0),
            ))
        );
    }

    #[test]
    fn parse_is_between_instructions() {
        assert_eq!(
            is_between("SHOVEL is between F and C"),
            Some((
                "SHOVEL".to_string(),
                PositionReference::Between("F".to_string(), "C".to_string()),
            ))
        );
        assert_eq!(
            is_between("D is between E and B"),
            Some((
                "D".to_string(),
                PositionReference::Between("E".to_string(), "B".to_string()),
            ))
        );
    }

    #[test]
    fn get_id_and_operation_parses_each_instruction_kind() {
        assert_eq!(
            get_id_and_operation("A is at 10606,13707".to_string()),
            ("A".to_string(), PositionReference::Set(10606, 13707))
        );
        assert_eq!(
            get_id_and_operation("C is -91,+60 from D".to_string()),
            (
                "C".to_string(),
                PositionReference::Relative("D".to_string(), -91, 60),
            )
        );
        assert_eq!(
            get_id_and_operation("SHOVEL is between F and C".to_string()),
            (
                "SHOVEL".to_string(),
                PositionReference::Between("F".to_string(), "C".to_string()),
            )
        );
    }
}
