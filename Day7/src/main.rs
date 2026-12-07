use regex::Regex;
use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(Debug, PartialEq)]
enum PositionReference {
    /** A position that is set directly */
    Set(i32, i32),
    /** A position that is relative to another position */
    Relative(String, i32, i32),
    /** A position that is between two other positions */
    Between(String, String),
    /** A position that we know oposite and between positions*/
    PartOfBetween(String, String),
}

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

// Partie 1
fn get_position_of_part_1(
    reader: impl BufRead,
    object_to_find: &str,
) -> Result<(i32, i32), Box<dyn Error>> {
    let mut id_and_reference: HashMap<String, PositionReference> = HashMap::new();
    for line in reader.lines() {
        let _line = line?;
        let (id, operation) = get_id_and_operation(_line);
        id_and_reference.insert(id, operation);
    }
    let position_to_find = id_and_reference.get(object_to_find).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("No origin found for object: {}", object_to_find),
        )
    })?;
    let mut position_map: HashMap<String, (i32, i32)> = HashMap::new();
    let mut positions_to_resolve: Vec<String> = vec![object_to_find.to_string()];
    let mut positions_to_check_dependencies: Vec<String> = vec![object_to_find.to_string()];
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
    let object_position = position_map.get(object_to_find).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("No position found for object: {}", object_to_find),
        )
    })?;
    Ok(*object_position)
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

// Partie 2
fn get_position_of_part_2(
    reader: impl BufRead,
    object_to_find: &str,
) -> Result<(i32, i32), Box<dyn Error>> {
    let mut id_and_reference: HashMap<String, Vec<PositionReference>> = HashMap::new();
    for line in reader.lines() {
        let _line = line?;
        let references = get_id_and_operation_and_related(_line);
        for (id, reference) in references {
            id_and_reference
                .entry(id)
                .or_insert_with(Vec::new)
                .push(reference);
        }
    }

    let mut position_map: HashMap<String, (i32, i32)> = HashMap::new();
    let mut has_position_been_updated = true;
    while has_position_been_updated {
        has_position_been_updated = false;
        let mut updated = 0;
        for (id, references) in id_and_reference.iter() {
            if !position_map.contains_key(id) {
                for position_reference in references.iter() {
                    if are_all_infos_ready_to_process(position_reference, &position_map) {
                        let position = get_position(position_reference, &position_map).unwrap();
                        position_map.insert(id.clone(), position);
                        has_position_been_updated = true;
                        updated += 1;
                        break;
                    }
                }
            }
        }
        println!("Updated stuff: {}", updated);
    }
    println!("Final position map: {:?}", position_map);
    Ok(*position_map.get(object_to_find).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("No position found for object: {}", object_to_find),
        )
    })?)
}

fn get_id_and_operation_and_related(line: String) -> Vec<(String, PositionReference)> {
    if let Some(references) = is_between_and_references(&line) {
        return references;
    }
    if let Some((id, reference)) = is_at(&line) {
        return vec![(id, reference)];
    }
    if let Some(references) = is_relative_and_references(&line) {
        return references;
    }
    panic!("Invalid line: {}", line);
}

fn is_relative_and_references(texte: &str) -> Option<Vec<(String, PositionReference)>> {
    let regex = Regex::new(r"^([A-Z]+) is ([+-]?[0-9]+),\s*([+-]?[0-9]+) from ([A-Z]+)$")
        .expect("regex valide");
    let captures = regex.captures(texte)?;

    Some(vec![
        (
            captures[1].to_string(),
            PositionReference::Relative(
                captures[4].to_string(),
                captures[2].parse().ok()?,
                captures[3].parse().ok()?,
            ),
        ),
        (
            captures[4].to_string(),
            PositionReference::Relative(
                captures[1].to_string(),
                -captures[2].parse().ok()?,
                -captures[3].parse().ok()?,
            ),
        ),
    ])
}

fn is_between_and_references(texte: &str) -> Option<Vec<(String, PositionReference)>> {
    let regex = Regex::new(r"^([A-Z]+) is between ([A-Z]+) and ([A-Z]+)$").expect("regex valide");
    let captures = regex.captures(texte)?;

    Some(vec![
        (
            captures[1].to_string(),
            PositionReference::Between(captures[2].to_string(), captures[3].to_string()),
        ),
        (
            captures[2].to_string(),
            PositionReference::PartOfBetween(captures[1].to_string(), captures[3].to_string()),
        ),
        (
            captures[3].to_string(),
            PositionReference::PartOfBetween(captures[1].to_string(), captures[2].to_string()),
        ),
    ])
}

fn are_all_infos_ready_to_process(
    position_reference: &PositionReference,
    position_map: &HashMap<String, (i32, i32)>,
) -> bool {
    match position_reference {
        PositionReference::Set(_, _) => true,
        PositionReference::Relative(id, _, _) => position_map.contains_key(id),
        PositionReference::Between(id1, id2) => {
            position_map.contains_key(id1) && position_map.contains_key(id2)
        }
        PositionReference::PartOfBetween(between_point_id, oposite_point_id) => {
            position_map.contains_key(between_point_id)
                && position_map.contains_key(oposite_point_id)
        }
    }
}

// Commun aux parties 1 et 2
fn is_at(texte: &str) -> Option<(String, PositionReference)> {
    let regex =
        Regex::new(r"^([A-Z]+) is at ([+-]?[0-9]+),\s*([+-]?[0-9]+)$").expect("regex valide");
    let captures = regex.captures(texte)?;

    Some((
        captures[1].to_string(),
        PositionReference::Set(captures[2].parse().ok()?, captures[3].parse().ok()?),
    ))
}

fn get_dependency_to_resolve(position_reference: &PositionReference) -> Option<Vec<String>> {
    match position_reference {
        PositionReference::Set(_, _) => None,
        PositionReference::Relative(id, _, _) => Some(vec![id.clone()]),
        PositionReference::Between(id1, id2) => Some(vec![id1.clone(), id2.clone()]), // or [id2.clone()], depending on your logic
        PositionReference::PartOfBetween(id1, id2) => Some(vec![id1.clone(), id2.clone()]), // or [id2.clone()], depending on your logic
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
        PositionReference::PartOfBetween(between_point_id, oposite_point_id) => {
            if let (Some((between_x1, between_y1)), Some((oposite_x2, oposite_y2))) = (
                position_map.get(between_point_id),
                position_map.get(oposite_point_id),
            ) {
                Some((2 * between_x1 - oposite_x2, 2 * between_y1 - oposite_y2))
            } else {
                panic!(
                    "Dependency not resolved for ids: {}, {}",
                    between_point_id, oposite_point_id
                );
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

        let result = get_position_of_part_1(Cursor::new(instructions), "SHOVEL").unwrap();
        assert_eq!(result, (10185, 13797));
    }
    #[test]
    fn runs_part_two_with_sample_instructions() {
        let instructions = "A is at 1,1
A is -1,-1 from B
B is -1,-1 from C
C is -1,-1 from D
W is at 0,0
D is between W and X  
";
        let result = get_position_of_part_2(Cursor::new(instructions), "X").unwrap();
        assert_eq!(result, (8, 8));
    }
    #[test]
    fn runs_part_two_with_simple_between() {
        let instructions = "A is at 0,0
B is at 1,1
B is between A and C
";
        let result = get_position_of_part_2(Cursor::new(instructions), "C").unwrap();
        assert_eq!(result, (2, 2));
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
