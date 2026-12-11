const ITEM_NUMBER: i64 = 2026;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::solve(part_one, part_two)
}

fn execute(accumulator: i64, instruction: &str) -> Option<i64> {
    let (operation, condition_holds) =
        if let Some((operation, bound)) = instruction.split_once(" if acc < ") {
            (operation, accumulator < bound.parse().ok()?)
        } else if let Some((operation, bound)) = instruction.split_once(" if acc > ") {
            (operation, accumulator > bound.parse().ok()?)
        } else {
            (instruction, true)
        };
    if !condition_holds {
        return Some(accumulator);
    }
    if let Some(addend) = operation.strip_prefix("acc = acc + ") {
        accumulator.checked_add(addend.parse().ok()?)
    } else {
        let minuend = operation.strip_prefix("acc = ")?.strip_suffix(" - acc")?;
        minuend.parse::<i64>().ok()?.checked_sub(accumulator)
    }
}

fn location(program: &str, item_number: i64) -> Option<i64> {
    program.lines().try_fold(item_number, execute)
}

fn part_one(input: &str) -> i64 {
    location(input, ITEM_NUMBER).unwrap_or_default()
}

fn part_two(_input: &str) -> usize {
    todo!("solve part two")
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

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(""), 0);
    }
}
