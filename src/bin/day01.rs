use std::cmp::Reverse;
use std::collections::HashMap;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::solve(part_one, part_two)
}

fn part_one(input: &str) -> usize {
    let mut counts: HashMap<usize, usize> = HashMap::new();
    for id in input.lines().filter_map(|line| line.trim().parse().ok()) {
        *counts.entry(id).or_default() += 1;
    }
    let mut by_count: Vec<_> = counts.into_iter().collect();

    by_count.sort_unstable_by_key(|&(id, count)| Reverse((count, id)));

    by_count.iter().take(3).map(|&(id, _)| id).product()
}

fn part_two(input: &str) -> usize {
    let mut counts: HashMap<usize, usize> = HashMap::new();
    for id in input.lines().filter_map(|line| line.trim().parse().ok()) {
        *counts.entry(id).or_default() += 1;
    }
    let mut by_count: Vec<_> = counts.into_iter().collect();

    by_count.sort_unstable_by_key(|&(id, count)| (count, id));

    by_count.iter().take(3).map(|&(id, _)| id).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str =
        "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(EXAMPLE), 186_276);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(EXAMPLE), 193_050);
    }
}
