use crate::parser::{PositionReference, is_at, is_between, is_relative};
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, ToPrimitive, Zero};
use std::collections::BTreeMap;
use std::error::Error;
use std::io::BufRead;

pub(crate) fn get_position_of_part_2(
    reader: impl BufRead,
    object_to_find: &str,
) -> Result<(i32, i32), Box<dyn Error>> {
    // Each basis equation has a normalized pivot and only later variables.
    let mut basis: BTreeMap<String, Equation> = BTreeMap::new();
    let mut object_exists = false;

    for line in reader.lines() {
        let line = line?;
        let text = line.trim();
        let (id, reference) = is_between(text)
            .or_else(|| is_at(text))
            .or_else(|| is_relative(text))
            .ok_or_else(|| invalid_data(format!("Invalid line: {line}")))?;
        object_exists |= id == object_to_find
            || match &reference {
                PositionReference::Set(_, _) => false,
                PositionReference::Relative(other, _, _) => other == object_to_find,
                PositionReference::Between(first, second) => {
                    first == object_to_find || second == object_to_find
                }
            };
        let mut equation = Equation::from_reference(id, reference);

        loop {
            let Some((pivot, coefficient)) = equation.coefficients.first_key_value() else {
                if !equation.x.is_zero() || !equation.y.is_zero() {
                    return Err(
                        invalid_data(format!("Inconsistent position constraints: {line}")).into(),
                    );
                }
                break;
            };
            let pivot = pivot.clone();
            let coefficient = coefficient.clone();
            if let Some(existing) = basis.get(&pivot) {
                equation.subtract_multiple(existing, &coefficient);
            } else {
                equation.normalize(&coefficient);
                basis.insert(pivot, equation);
                break;
            }
        }
    }

    if !object_exists {
        return Err(invalid_data(format!(
            "No position reference found for object: {object_to_find}"
        ))
        .into());
    }
    let mut target = Equation::empty();
    target.add_coefficient(object_to_find.to_string(), BigRational::one());
    let mut x = BigRational::zero();
    let mut y = BigRational::zero();
    // Eliminate pivots from the target; any remaining variables are unconstrained.
    while let Some((pivot, coefficient)) = target
        .coefficients
        .iter()
        .find(|(id, _)| basis.contains_key(*id))
    {
        let coefficient = coefficient.clone();
        let existing = &basis[pivot];
        x += &coefficient * &existing.x;
        y += &coefficient * &existing.y;
        target.subtract_multiple(existing, &coefficient);
    }
    if !target.coefficients.is_empty() {
        return Err(invalid_data(format!(
            "Position is not uniquely determined for object: {object_to_find}"
        ))
        .into());
    }
    let coordinate = |value: BigRational| {
        if !value.is_integer() {
            return Err(invalid_data(format!(
                "Non-integer position for object: {object_to_find}"
            )));
        }
        value.to_integer().to_i32().ok_or_else(|| {
            invalid_data(format!(
                "Position is out of range for object: {object_to_find}"
            ))
        })
    };
    Ok((coordinate(x)?, coordinate(y)?))
}

fn invalid_data(message: String) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidData, message)
}

struct Equation {
    coefficients: BTreeMap<String, BigRational>,
    x: BigRational,
    y: BigRational,
}

impl Equation {
    fn empty() -> Self {
        Self {
            coefficients: BTreeMap::new(),
            x: BigRational::zero(),
            y: BigRational::zero(),
        }
    }

    fn from_reference(id: String, reference: PositionReference) -> Self {
        let mut equation = Self::empty();
        match reference {
            PositionReference::Set(x, y) => {
                equation.add_coefficient(id, BigRational::one());
                equation.x = BigRational::from_integer(BigInt::from(x));
                equation.y = BigRational::from_integer(BigInt::from(y));
            }
            PositionReference::Relative(other, dx, dy) => {
                equation.add_coefficient(id, BigRational::one());
                equation.add_coefficient(other, -BigRational::one());
                equation.x = BigRational::from_integer(BigInt::from(dx));
                equation.y = BigRational::from_integer(BigInt::from(dy));
            }
            PositionReference::Between(first, second) => {
                equation.add_coefficient(id, BigRational::from_integer(BigInt::from(2)));
                equation.add_coefficient(first, -BigRational::one());
                equation.add_coefficient(second, -BigRational::one());
            }
        }
        equation
    }

    fn add_coefficient(&mut self, id: String, coefficient: BigRational) {
        *self.coefficients.entry(id).or_default() += coefficient;
        self.coefficients.retain(|_, value| !value.is_zero());
    }

    fn normalize(&mut self, coefficient: &BigRational) {
        for value in self.coefficients.values_mut() {
            *value /= coefficient;
        }
        self.x /= coefficient;
        self.y /= coefficient;
    }

    fn subtract_multiple(&mut self, other: &Self, coefficient: &BigRational) {
        for (id, value) in &other.coefficients {
            self.add_coefficient(id.clone(), -(coefficient * value));
        }
        self.x -= coefficient * &other.x;
        self.y -= coefficient * &other.y;
    }
}
