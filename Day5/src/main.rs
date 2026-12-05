use regex::Regex;
use std::collections::HashSet;
use std::env;
use std::error::Error;
use std::fs::File;
use std::io::Read;
fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args().nth(1).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Usage: day3 <chemin-vers-le-fichier-txt>",
        )
    })?;
    let mut file = File::open(&path)?;
    let mut instructions = String::new();
    file.read_to_string(&mut instructions)?;
    let part_1_result = part_1(&instructions);
    println!("Part 1 Result: {}", part_1_result);
    let part_2_result = part_2(&instructions);
    println!("Part 2 Result: {}", part_2_result);
    Ok(())
}

fn part_1(instructions: &str) -> u64 {
    let mut results_found: HashSet<u64> = HashSet::new();
    let instructions: Vec<&str> = instructions.split(' ').map(|s| s.trim()).collect();
    execute_instructions(0, &instructions, &mut results_found, 3);
    results_found.iter().sum::<u64>()
}

fn execute_instructions(
    current_value: u64,
    instructions: &[&str],
    results_found: &mut HashSet<u64>,
    instruction_before_set_result: usize,
) -> () {
    if instruction_before_set_result > 0 {
        for instruction in instructions {
            let new_value = apply_operation(current_value, instruction);
            if new_value != 0 && !results_found.contains(&new_value) {
                results_found.insert(new_value);
            }
            execute_instructions(
                new_value,
                instructions,
                results_found,
                instruction_before_set_result - 1,
            );
        }
    }
}
fn part_2(instructions: &str) -> u64 {
    let mut results_found: HashSet<u64> = HashSet::new();
    let instructions: Vec<&str> = instructions.split(' ').map(|s| s.trim()).collect();
    println!("Instructions: {:?}", instructions);
    execute_instructions_part_2(0, &instructions, &mut results_found);

    results_found.iter().sum::<u64>()
}
fn execute_instructions_part_2(
    current_value: u64,
    instructions: &[&str],
    results_found: &mut HashSet<u64>,
) -> () {
    for instruction in instructions {
        let new_value = apply_operation(current_value, instruction);
        if new_value != 0 && new_value < 10000 && !results_found.contains(&new_value) {
            results_found.insert(new_value);
            execute_instructions_part_2(new_value, instructions, results_found);
        }
    }
}
fn apply_operation(current_value: u64, operation: &str) -> u64 {
    if let Some(add) = is_add(operation) {
        current_value * 10 + add
    } else if let Some(multiply) = is_multiply(operation) {
        current_value * multiply
    } else if let Some(divide) = is_divide(operation) {
        current_value / divide
    } else if let Some((source, target)) = is_a_to_b(operation) {
        current_value
            .to_string()
            .replace(source.to_string().as_str(), target.to_string().as_str())
            .parse()
            .unwrap_or(current_value)
    } else if operation == "[oct]" {
        transform_to_octal(current_value)
    } else if operation == "[bksp]" {
        current_value / 10
    } else {
        0
    }
}

fn is_a_to_b(texte: &str) -> Option<(u64, u64)> {
    let regex = Regex::new(r"^\[([0-9])->([0-9])\]$").expect("regex valide");
    let captures = regex.captures(texte)?;
    Some((captures[1].parse().ok()?, captures[2].parse().ok()?))
}
fn is_add(texte: &str) -> Option<u64> {
    let regex = Regex::new(r"^\[([0-9])\]$").expect("regex valide");
    let captures = regex.captures(texte)?;
    Some(captures[1].parse().ok()?)
}

fn is_multiply(texte: &str) -> Option<u64> {
    let regex = Regex::new(r"^\[\*([0-9])\]$").expect("regex valide");
    let captures = regex.captures(texte)?;
    Some(captures[1].parse().ok()?)
}
fn is_divide(texte: &str) -> Option<u64> {
    let regex = Regex::new(r"^\[\/([0-9])\]$").expect("regex valide");
    let captures = regex.captures(texte)?;
    Some(captures[1].parse().ok()?)
}

fn transform_to_octal(value: u64) -> u64 {
    format!("{value:o}").parse().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_instructions_return_4268_part_1() {
        let result = part_1("[9] [*9] [/2] [1->9] [oct] [bksp]");

        assert_eq!(result, 4268);
    }

    #[test]
    fn sample_instructions_return_35332647_part_2() {
        let result = part_2("[9] [*9] [/2] [1->9] [oct] [bksp]");

        assert_eq!(result, 35332647);
    }

    #[test]
    fn add_operation() {
        assert_eq!(apply_operation(0, "[5]"), 5);
        assert_eq!(apply_operation(1, "[5]"), 15);
    }

    #[test]
    fn multiply_operation() {
        assert_eq!(apply_operation(0, "[*5]"), 0);
        assert_eq!(apply_operation(5, "[*5]"), 25);
    }

    #[test]
    fn divide_operation() {
        assert_eq!(apply_operation(0, "[/7]"), 0);
        assert_eq!(apply_operation(118, "[/7]"), 16);
        assert_eq!(apply_operation(16, "[/7]"), 2);
        assert_eq!(apply_operation(9, "[/2]"), 4);
    }

    #[test]
    fn replace_digit_operation() {
        assert_eq!(apply_operation(101, "[1->8]"), 808);
    }

    #[test]
    fn octal_operation() {
        assert_eq!(apply_operation(123, "[oct]"), 173);
        assert_eq!(apply_operation(173, "[oct]"), 255);
    }

    #[test]
    fn backspace_operation() {
        assert_eq!(apply_operation(26, "[bksp]"), 2);
        assert_eq!(apply_operation(0, "[bksp]"), 0);
    }
}
