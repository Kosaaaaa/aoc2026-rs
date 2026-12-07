use std::collections::HashMap;

type Point = (i128, i128);

struct Equation<'a> {
    coefficients: HashMap<&'a str, i128>,
    constant: Point,
}

impl<'a> Equation<'a> {
    fn new(terms: &[(&'a str, i128)], constant: Point) -> Self {
        let mut coefficients = HashMap::new();
        for &(name, coefficient) in terms {
            *coefficients.entry(name).or_default() += coefficient;
        }
        coefficients.retain(|_, coefficient| *coefficient != 0);
        Self {
            coefficients,
            constant,
        }
    }

    fn eliminate(&self, other: &Self, name: &str) -> Option<Self> {
        let scale = *other.coefficients.get(name)?;
        let other_scale = *self.coefficients.get(name)?;
        let combine = |value: i128, other_value: i128| {
            value
                .checked_mul(scale)?
                .checked_sub(other_value.checked_mul(other_scale)?)
        };
        let mut coefficients = HashMap::new();
        for &term in self.coefficients.keys().chain(other.coefficients.keys()) {
            let value = self.coefficients.get(term).copied().unwrap_or_default();
            let other_value = other.coefficients.get(term).copied().unwrap_or_default();
            coefficients.insert(term, combine(value, other_value)?);
        }
        coefficients.retain(|_, coefficient| *coefficient != 0);
        let constant = (
            combine(self.constant.0, other.constant.0)?,
            combine(self.constant.1, other.constant.1)?,
        );
        Some(Self {
            coefficients,
            constant,
        })
    }

    fn reduced(mut self) -> Self {
        let divisor = self
            .coefficients
            .values()
            .chain([&self.constant.0, &self.constant.1])
            .fold(0, |divisor, value| gcd(divisor, value.unsigned_abs()));
        if let Ok(divisor) = i128::try_from(divisor)
            && divisor > 1
        {
            for coefficient in self.coefficients.values_mut() {
                *coefficient /= divisor;
            }
            self.constant = (self.constant.0 / divisor, self.constant.1 / divisor);
        }
        self
    }

    fn solve_for(&self, name: &str) -> Option<Point> {
        if self.coefficients.len() != 1 {
            return None;
        }
        let &coefficient = self.coefficients.get(name)?;
        Some((
            divide_exactly(self.constant.0, coefficient)?,
            divide_exactly(self.constant.1, coefficient)?,
        ))
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::solve(part_one, part_two)
}

fn gcd(first: u128, second: u128) -> u128 {
    if second == 0 {
        first
    } else {
        gcd(second, first % second)
    }
}

fn divide_exactly(numerator: i128, denominator: i128) -> Option<i128> {
    (numerator.checked_rem(denominator)? == 0).then_some(numerator / denominator)
}

fn parse_point(text: &str) -> Option<Point> {
    let (x, y) = text.split_once(',')?;
    Some((x.parse().ok()?, y.parse().ok()?))
}

fn parse_equation(line: &str) -> Option<Equation<'_>> {
    let (name, rest) = line.split_once(" is ")?;
    if let Some(point) = rest.strip_prefix("at ") {
        Some(Equation::new(&[(name, 1)], parse_point(point)?))
    } else if let Some(others) = rest.strip_prefix("between ") {
        let (first, second) = others.split_once(" and ")?;
        Some(Equation::new(
            &[(name, 2), (first, -1), (second, -1)],
            (0, 0),
        ))
    } else {
        let (offset, other) = rest.split_once(" from ")?;
        Some(Equation::new(
            &[(name, 1), (other, -1)],
            parse_point(offset)?,
        ))
    }
}

fn row_reduce(input: &str) -> Option<Vec<(&str, Equation<'_>)>> {
    let mut pivots: Vec<(&str, Equation)> = Vec::new();
    for mut equation in input.lines().filter_map(parse_equation) {
        for (pivot_name, pivot) in &pivots {
            if equation.coefficients.contains_key(pivot_name) {
                equation = equation.eliminate(pivot, pivot_name)?.reduced();
            }
        }
        let Some(&pivot_name) = equation.coefficients.keys().next() else {
            if equation.constant != (0, 0) {
                return None;
            }
            continue;
        };
        for (_, other) in &mut pivots {
            if other.coefficients.contains_key(pivot_name) {
                *other = other.eliminate(&equation, pivot_name)?.reduced();
            }
        }
        pivots.push((pivot_name, equation));
    }
    Some(pivots)
}

fn locate(input: &str, name: &str) -> Option<Point> {
    let pivots = row_reduce(input)?;
    let (_, equation) = pivots.iter().find(|(pivot_name, _)| *pivot_name == name)?;
    equation.solve_for(name)
}

fn answer(input: &str, name: &str) -> String {
    locate(input, name)
        .map(|(x, y)| format!("{x},{y}"))
        .unwrap_or_default()
}

fn part_one(input: &str) -> String {
    answer(input, "SHOVEL")
}

fn part_two(input: &str) -> String {
    answer(input, "X")
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case(
        "A is at 10606,13707\nB is +17,-161 from A\nC is -91,+60 from D\nE is at 10379,13888\nG is +0,-0 from H\nSHOVEL is between F and C\nF is at 9960,13817\nD is between E and B",
        "10185,13797"
    )]
    fn test_part_one(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(part_one(input), expected);
    }

    #[rstest]
    #[case("A is at 0,0\nB is between A and C\nB is at 2,4\nD is +1,+1 from C", "D", Some((5, 9)))]
    #[case("A is at 0,0\nP is between A and Q\nP is +1,+1 from Q", "P", Some((-1, -1)))]
    #[case("G is +0,-0 from H", "G", None)]
    fn test_locate(#[case] input: &str, #[case] name: &str, #[case] expected: Option<Point>) {
        assert_eq!(locate(input, name), expected);
    }
}
