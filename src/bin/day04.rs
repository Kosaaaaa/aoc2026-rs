fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::solve(part_one, part_two)
}

/// Whether a list of `period` instructions, repeated, can print `barcode`: every pair of known
/// colors a multiple of `period` apart must agree, since both come from the same instruction.
fn fits(barcode: &[u8], period: usize) -> bool {
    (0..period).all(|offset| {
        let mut known = barcode
            .iter()
            .skip(offset)
            .step_by(period)
            .filter(|&&color| color != b'?');
        known
            .next()
            .is_none_or(|first| known.all(|color| color == first))
    })
}

/// The fewest instructions that print `barcode`.
fn minimum_period(barcode: &[u8]) -> usize {
    // Copying the barcode always fits, and the printer needs at least one instruction.
    (1..barcode.len())
        .find(|&period| fits(barcode, period))
        .unwrap_or(barcode.len().max(1))
}

fn part_one(input: &str) -> usize {
    input
        .lines()
        .map(|line| minimum_period(line.as_bytes()))
        .sum()
}

fn part_two(input: &str) -> usize {
    let barcode: Vec<u8> = input.lines().flat_map(str::bytes).collect();
    minimum_period(&barcode)
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    #[case("rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???", 16)]
    fn test_part_one(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part_one(input), expected);
    }

    #[rstest]
    #[case(
        "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r",
        16
    )]
    #[case(
        "rro???g?g?????r???????g???yy?v?o\n???vb?g???y??v?or????r?o\n????????r??v?r",
        16
    )]
    fn test_part_two(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part_two(input), expected);
    }
}
