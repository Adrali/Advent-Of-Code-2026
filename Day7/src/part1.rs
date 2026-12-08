use crate::parser::{PositionReference, get_id_and_operation};
use std::collections::HashMap;
use std::error::Error;
use std::io::BufRead;

pub(crate) fn get_position_of_part_1(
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
