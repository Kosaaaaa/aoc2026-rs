use std::ops::Range;

const ITEM_NUMBER: i64 = 2026;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::solve(part_one, part_two)
}

enum Operation {
    Add(i64),
    SubtractFrom(i64),
}

struct Instruction {
    operation: Operation,
    run_range: Range<i64>,
    skip_range: Range<i64>,
}

impl Instruction {
    fn parse(line: &str) -> Option<Self> {
        let (operation, run_range, skip_range) =
            if let Some((operation, bound)) = line.split_once(" if acc < ") {
                let bound = bound.parse().ok()?;
                (operation, i64::MIN..bound, bound..i64::MAX)
            } else if let Some((operation, bound)) = line.split_once(" if acc > ") {
                let first_run = bound.parse::<i64>().ok()? + 1;
                (operation, first_run..i64::MAX, i64::MIN..first_run)
            } else {
                (line, i64::MIN..i64::MAX, i64::MAX..i64::MAX)
            };
        let operation = if let Some(addend) = operation.strip_prefix("acc = acc + ") {
            Operation::Add(addend.parse().ok()?)
        } else {
            let minuend = operation.strip_prefix("acc = ")?.strip_suffix(" - acc")?;
            Operation::SubtractFrom(minuend.parse().ok()?)
        };
        Some(Self {
            operation,
            run_range,
            skip_range,
        })
    }

    fn execute(&self, accumulator: i64) -> i64 {
        if !self.run_range.contains(&accumulator) {
            return accumulator;
        }
        match self.operation {
            Operation::Add(addend) => accumulator + addend,
            Operation::SubtractFrom(minuend) => minuend - accumulator,
        }
    }

    fn inputs_of(&self, outputs: &Range<i64>) -> [Range<i64>; 2] {
        let run_inputs = match self.operation {
            Operation::Add(addend) => outputs.start - addend..outputs.end - addend,
            Operation::SubtractFrom(minuend) => {
                minuend - outputs.end + 1..minuend - outputs.start + 1
            }
        };
        [
            intersection(&run_inputs, &self.run_range),
            intersection(outputs, &self.skip_range),
        ]
    }
}

fn parse(input: &str) -> Option<Vec<Instruction>> {
    input.lines().map(Instruction::parse).collect()
}

fn intersection(first: &Range<i64>, second: &Range<i64>) -> Range<i64> {
    first.start.max(second.start)..first.end.min(second.end)
}

fn merge_adjacent(mut ranges: Vec<Range<i64>>) -> Vec<Range<i64>> {
    ranges.retain(|range| !range.is_empty());
    ranges.sort_unstable_by_key(|range| range.start);
    ranges.dedup_by(|next, previous| {
        let is_adjacent = previous.end == next.start;
        if is_adjacent {
            previous.end = next.end;
        }
        is_adjacent
    });
    ranges
}

fn inputs_producing(instructions: &[Instruction], output: i64) -> Vec<Range<i64>> {
    let target = output..output + 1;
    instructions
        .iter()
        .rev()
        .fold(vec![target], |outputs, instruction| {
            // Each input has one output, so the inputs of disjoint ranges never overlap.
            merge_adjacent(
                outputs
                    .iter()
                    .flat_map(|range| instruction.inputs_of(range))
                    .collect(),
            )
        })
}

fn part_one(input: &str) -> i64 {
    parse(input)
        .map(|instructions| {
            instructions
                .iter()
                .fold(ITEM_NUMBER, |accumulator, instruction| {
                    instruction.execute(accumulator)
                })
        })
        .unwrap_or_default()
}

fn part_two(input: &str) -> i64 {
    parse(input)
        .map(|instructions| {
            inputs_producing(&instructions, ITEM_NUMBER)
                .into_iter()
                .map(|range| range.end - range.start)
                .sum()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case(
        "acc = acc + 48 if acc < 460\nacc = 1538 - acc\nacc = 2109 - acc if acc > 1055\nacc = acc + 513\nacc = acc + -8 if acc > 1554\nacc = 3937 - acc\nacc = 4773 - acc if acc > 2385\nacc = acc + 1 if acc > 2380\nacc = 4765 - acc if acc < 2382\nacc = acc + -1 if acc < 2384\nacc = 4769 - acc if acc < 2385\nacc = acc + -359",
        3545
    )]
    fn test_part_one(#[case] input: &str, #[case] expected: i64) {
        assert_eq!(part_one(input), expected);
    }

    #[rstest]
    #[case(
        "acc = acc + 48 if acc < 460\nacc = 1538 - acc\nacc = 2109 - acc if acc > 1055\nacc = acc + 513\nacc = acc + -8 if acc > 1554\nacc = 3937 - acc\nacc = 4773 - acc if acc > 2385\nacc = acc + 1 if acc > 2380\nacc = 4765 - acc if acc < 2382\nacc = acc + -1 if acc < 2384\nacc = 4769 - acc if acc < 2385\nacc = acc + -359",
        40
    )]
    fn test_part_two(#[case] input: &str, #[case] expected: i64) {
        assert_eq!(part_two(input), expected);
    }
}
