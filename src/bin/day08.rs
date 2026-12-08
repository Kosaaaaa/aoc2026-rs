/// How far part two moves the password start.
const START_OFFSET: usize = 100_000_000_000_000;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::solve(part_one, part_two)
}

struct Parameters<'a> {
    seed: &'a str,
    start: usize,
    length: usize,
}

fn parse(input: &str) -> Option<Parameters<'_>> {
    let mut seed = None;
    let mut start = None;
    let mut length = None;
    for line in input.lines() {
        if let Some(value) = line.strip_prefix("Seed: ") {
            seed = Some(value.trim());
        } else if let Some(value) = line.strip_prefix("Password start: ") {
            start = value.trim().parse().ok();
        } else if let Some(value) = line.strip_prefix("Password length: ") {
            length = value.trim().parse().ok();
        }
    }
    Some(Parameters {
        seed: seed?,
        start: start?,
        length: length?,
    })
}

/// The letter at `position` (counted from 0) of the seed, once extended far enough.
///
/// Every letter past the seed is a copy of an earlier one, so this follows the copies back into the
/// seed instead of building the extended string. Step `n + 1` appends the letters at positions `n`
/// through `2 * n` in reverse, so the letter `k` places into that step's block copies position
/// `2 * n - k`. Each jump lands near the square root of where it started, so few are needed.
fn letter_at(seed: &[u8], mut position: usize) -> Option<u8> {
    while let Some(offset) = position.checked_sub(seed.len()) {
        let step = (offset.checked_mul(8)?.checked_add(1)?.isqrt() - 1) / 2;
        let block_start = step * (step + 1) / 2;
        let source = (2 * step).checked_sub(offset - block_start)?;
        if source >= seed.len() + block_start {
            return None;
        }
        position = source;
    }
    seed.get(position).copied()
}

/// The `length` letters from position `start` (counted from 1) of the extended seed.
fn password(seed: &str, start: usize, length: usize) -> Option<String> {
    let first = start.checked_sub(1)?;
    let end = first.checked_add(length)?;
    let letters = (first..end)
        .map(|position| letter_at(seed.as_bytes(), position))
        .collect::<Option<Vec<_>>>()?;
    String::from_utf8(letters).ok()
}

fn part_one(input: &str) -> String {
    parse(input)
        .and_then(|parameters| password(parameters.seed, parameters.start, parameters.length))
        .unwrap_or_default()
}

fn part_two(input: &str) -> String {
    parse(input)
        .and_then(|parameters| {
            password(
                parameters.seed,
                parameters.start.checked_add(START_OFFSET)?,
                parameters.length,
            )
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("Seed: abcde\nPassword start: 60\nPassword length: 8", "dceacbed")]
    fn test_part_one(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(part_one(input), expected);
    }

    #[rstest]
    #[case("abcde", 1, 5, Some("abcde".to_owned()))]
    #[case("abcde", 1, 11, Some("abcdeacbedc".to_owned()))]
    #[case("a", 1, 4, None)]
    fn test_password(
        #[case] seed: &str,
        #[case] start: usize,
        #[case] length: usize,
        #[case] expected: Option<String>,
    ) {
        assert_eq!(password(seed, start, length), expected);
    }

    #[rstest]
    #[case("Seed: abcde\nPassword start: 60\nPassword length: 8", "edebcaac")]
    fn test_part_two(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(part_two(input), expected);
    }
}
