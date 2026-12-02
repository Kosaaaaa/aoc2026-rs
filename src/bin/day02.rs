fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::solve(part_one, part_two)
}

const COLORS: &str = "roygbv";

fn part_one(input: &str) -> usize {
    let mut position = 0;
    let mut distance = 0;
    for target in input.trim().chars().filter_map(|color| COLORS.find(color)) {
        // Stepping one waypoint first makes a repeated color travel a full cycle instead of zero.
        let step = (target + COLORS.len() - position - 1) % COLORS.len() + 1;
        distance += step;
        position = target;
    }
    distance
}

fn part_two(input: &str) -> usize {
    let mut counts = [0; COLORS.len()];
    for color in input.trim().chars().filter_map(|color| COLORS.find(color)) {
        if let Some(count) = counts.get_mut(color) {
            *count += 1;
        }
    }
    let mut position = 0;
    let mut distance = 0;
    // Try the longest step first: a full cycle back to the current color, then each shorter one.
    while let Some((step, target)) = (1..=COLORS.len())
        .rev()
        .map(|step| (step, (position + step) % COLORS.len()))
        .find(|&(_, target)| counts.get(target).is_some_and(|&count| count > 0))
    {
        if let Some(count) = counts.get_mut(target) {
            *count -= 1;
        }
        distance += step;
        position = target;
    }
    distance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one("obbvb\n"), 16);
        assert_eq!(part_one("roygbv\n"), 11);
        assert_eq!(part_one("vbgyor\n"), 30);
        assert_eq!(part_one("vvvvvv\n"), 35);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two("rybryb\n"), 32);
        assert_eq!(part_two("vrvbvg\n"), 33);
        assert_eq!(part_two("groovyyoyo\n"), 55);
        assert_eq!(part_two("roygbvroygbvroygbv\n"), 103);
    }
}
