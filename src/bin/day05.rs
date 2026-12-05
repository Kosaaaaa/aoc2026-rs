use std::collections::HashSet;

const SCREEN_MAXIMUM: u64 = 9_999;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::solve(part_one, part_two)
}

#[derive(Debug, Clone, PartialEq)]
enum Button<'a> {
    Append { digits: u64, shift: u64 },
    Multiply(u64),
    Divide(u64),
    Replace(&'a str, &'a str),
    Octal,
    Backspace,
}

impl<'a> Button<'a> {
    fn parse(token: &'a str) -> Option<Self> {
        let label = token.strip_prefix('[')?.strip_suffix(']')?;
        if label == "oct" {
            return Some(Self::Octal);
        }
        if label == "bksp" {
            return Some(Self::Backspace);
        }
        if let Some(factor) = label.strip_prefix('*') {
            return factor.parse().ok().map(Self::Multiply);
        }
        if let Some(divisor) = label.strip_prefix('/') {
            return divisor.parse().ok().map(Self::Divide);
        }
        if let Some((from, to)) = label.split_once("->") {
            return Some(Self::Replace(from, to));
        }
        if !label.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        let shift = 10_u64.checked_pow(u32::try_from(label.len()).ok()?)?;
        label
            .parse()
            .ok()
            .map(|digits| Self::Append { digits, shift })
    }

    fn press(&self, value: u64) -> Option<u64> {
        match self {
            Self::Append { digits, shift } => value.checked_mul(*shift)?.checked_add(*digits),
            Self::Multiply(factor) => value.checked_mul(*factor),
            Self::Divide(divisor) => value.checked_div(*divisor),
            Self::Replace(from, to) => value.to_string().replace(from, to).parse().ok(),
            Self::Octal => format!("{value:o}").parse().ok(),
            Self::Backspace => Some(value / 10),
        }
    }
}

/// Every value shown after at most `presses` presses, starting from 0. Values above `maximum` are
/// dropped and never pressed further. The search stops early once no press shows a new value, so
/// `usize::MAX` presses searches until no new value appears.
fn reachable(buttons: &[Button], presses: usize, maximum: u64) -> HashSet<u64> {
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];
    for _ in 0..presses {
        if frontier.is_empty() {
            break;
        }
        frontier = frontier
            .iter()
            .flat_map(|&value| buttons.iter().filter_map(move |button| button.press(value)))
            .filter(|&value| value <= maximum)
            .filter(|&value| seen.insert(value))
            .collect();
    }
    seen
}

fn parse_buttons(input: &str) -> Vec<Button<'_>> {
    input.split_whitespace().filter_map(Button::parse).collect()
}

fn part_one(input: &str) -> u128 {
    reachable(&parse_buttons(input), 3, u64::MAX)
        .iter()
        .map(|&value| u128::from(value))
        .sum()
}

fn part_two(input: &str) -> u64 {
    reachable(&parse_buttons(input), usize::MAX, SCREEN_MAXIMUM)
        .iter()
        .sum()
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("[3]", 0, 3)]
    #[case("[3]", 3, 33)]
    #[case("[*11]", 0, 0)]
    #[case("[*11]", 123, 1353)]
    #[case("[/7]", 118, 16)]
    #[case("[/7]", 16, 2)]
    #[case("[1->8]", 101, 808)]
    #[case("[0->8]", 0, 8)]
    #[case("[oct]", 123, 173)]
    #[case("[oct]", 173, 255)]
    #[case("[bksp]", 26, 2)]
    #[case("[bksp]", 2, 0)]
    #[case("[bksp]", 0, 0)]
    fn test_press(#[case] token: &str, #[case] value: u64, #[case] expected: u64) {
        assert_eq!(
            Button::parse(token).and_then(|button| button.press(value)),
            Some(expected)
        );
    }

    #[rstest]
    #[case("[9] [*9] [/2] [1->9] [oct] [bksp]", 4268)]
    #[case("[4000000000000000000] [*3] [*4]", 32_000_000_000_000_000_000)]
    fn test_part_one(#[case] input: &str, #[case] expected: u128) {
        assert_eq!(part_one(input), expected);
    }

    #[rstest]
    #[case("[9] [*9] [/2] [1->9] [oct] [bksp]", 35_332_647)]
    fn test_part_two(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part_two(input), expected);
    }
}
