
use crate::parser::{PositionReference, get_id_and_operation, is_at, is_between, is_relative};
use crate::part1::get_position_of_part_1;
use crate::part2::get_position_of_part_2;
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
fn resolves_mutually_dependent_positions() {
    let instructions = "A is at 0,0
B is -1,0 from C
B is between A and C
D is +1,+1 from E
";
    assert_eq!(
        get_position_of_part_2(Cursor::new(instructions), "C").unwrap(),
        (2, 0)
    );
}

#[test]
fn reports_undetermined_and_inconsistent_constraints() {
    let undetermined = "A is at 0,0\nB is between A and C\n";
    let error = get_position_of_part_2(Cursor::new(undetermined), "B").unwrap_err();
    assert!(error.to_string().contains("not uniquely determined"));

    let inconsistent = "A is at 0,0\nA is at 1,0\n";
    let error = get_position_of_part_2(Cursor::new(inconsistent), "A").unwrap_err();
    assert!(error.to_string().contains("Inconsistent"));
}

#[test]
fn reports_non_integer_position() {
    let instructions = "A is at 0,0\nC is at 1,1\nB is between A and C\n";
    let error = get_position_of_part_2(Cursor::new(instructions), "B").unwrap_err();
    assert!(error.to_string().contains("Non-integer"));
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
