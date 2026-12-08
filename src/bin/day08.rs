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
            start = value
                .trim()
                .parse::<usize>()
                .ok()
                .and_then(|one_based| one_based.checked_sub(1));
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

fn triangular(index: usize) -> usize {
    index * (index + 1) / 2
}

fn triangular_index_at_or_below(value: usize) -> Option<usize> {
    Some((value.checked_mul(8)?.checked_add(1)?.isqrt() - 1) / 2)
}

fn mirrored_source(step: usize, block_offset: usize, built_length: usize) -> Option<usize> {
    let source = (2 * step).checked_sub(block_offset)?;
    (source < built_length).then_some(source)
}

fn letter_at(seed: &[u8], mut position: usize) -> Option<u8> {
    while let Some(offset) = position.checked_sub(seed.len()) {
        let step = triangular_index_at_or_below(offset)?;
        let block_start = triangular(step);
        position = mirrored_source(step, offset - block_start, seed.len() + block_start)?;
    }
    seed.get(position).copied()
}

fn password(seed: &str, start: usize, length: usize) -> Option<String> {
    let end = start.checked_add(length)?;
    let letters = (start..end)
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
    #[case("abcde", 0, 5, Some("abcde".to_owned()))]
    #[case("abcde", 0, 11, Some("abcdeacbedc".to_owned()))]
    #[case("a", 0, 4, None)]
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
