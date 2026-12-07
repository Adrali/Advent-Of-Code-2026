use regex::Regex;

#[derive(Debug, PartialEq)]
pub(crate) enum PositionReference {
    /** A position that is set directly */
    Set(i32, i32),
    /** A position that is relative to another position */
    Relative(String, i32, i32),
    /** A position that is between two other positions */
    Between(String, String),
}

pub(crate) fn get_id_and_operation(line: String) -> (String, PositionReference) {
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

pub(crate) fn is_between(texte: &str) -> Option<(String, PositionReference)> {
    let regex = Regex::new(r"^([A-Z]+) is between ([A-Z]+) and ([A-Z]+)$").expect("regex valide");
    let captures = regex.captures(texte)?;

    Some((
        captures[1].to_string(),
        PositionReference::Between(captures[2].to_string(), captures[3].to_string()),
    ))
}

pub(crate) fn is_relative(texte: &str) -> Option<(String, PositionReference)> {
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

pub(crate) fn is_at(texte: &str) -> Option<(String, PositionReference)> {
    let regex =
        Regex::new(r"^([A-Z]+) is at ([+-]?[0-9]+),\s*([+-]?[0-9]+)$").expect("regex valide");
    let captures = regex.captures(texte)?;

    Some((
        captures[1].to_string(),
        PositionReference::Set(captures[2].parse().ok()?, captures[3].parse().ok()?),
    ))
}
