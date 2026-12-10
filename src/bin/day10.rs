use std::collections::hash_map::Entry;
use std::collections::{HashMap, VecDeque};

type Position = (usize, usize);

fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::solve(part_one, part_two)
}

/// The positions of every `tile` in the region.
fn positions(grid: &[&[u8]], tile: u8) -> Vec<Position> {
    grid.iter()
        .enumerate()
        .flat_map(|(row, line)| {
            line.iter()
                .enumerate()
                .filter(move |&(_, &other)| other == tile)
                .map(move |(column, _)| (row, column))
        })
        .collect()
}

/// The fewest moves from `start` to every position that it reaches.
fn distances(grid: &[&[u8]], start: Position) -> HashMap<Position, usize> {
    let mut distances = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([(start, 0)]);
    while let Some(((row, column), distance)) = queue.pop_front() {
        // A step off the top or left edge wraps to an index that the grid does not have.
        for (row, column) in [
            (row.wrapping_sub(1), column),
            (row, column + 1),
            (row + 1, column),
            (row, column.wrapping_sub(1)),
        ] {
            if let Some(&tile) = grid.get(row).and_then(|line| line.get(column))
                && tile != b'#'
                && let Entry::Vacant(entry) = distances.entry((row, column))
            {
                entry.insert(distance + 1);
                queue.push_back(((row, column), distance + 1));
            }
        }
    }
    distances
}

/// The fewest moves that put every robot of the region on its own shelter, if that is possible.
///
/// Robots never cost each other extra moves: when one blocks another, the two swap destinations
/// and the blocking robot walks the rest of the path. So this is the cheapest way to pair robots
/// with shelters.
fn fewest_moves(region: &str) -> Option<usize> {
    let grid: Vec<&[u8]> = region.lines().map(str::as_bytes).collect();
    let shelters = positions(&grid, b'S');
    // The fewest moves of the robots placed so far, by the set of shelters they take, one bit each.
    let mut costs: HashMap<u32, usize> = HashMap::from([(0, 0)]);
    for robot in positions(&grid, b'@') {
        let distances = distances(&grid, robot);
        let mut next_costs = HashMap::new();
        for (taken, cost) in costs {
            for (index, shelter) in shelters.iter().enumerate() {
                if taken & (1 << index) == 0
                    && let Some(distance) = distances.get(shelter)
                {
                    let next_cost = next_costs.entry(taken | (1 << index)).or_insert(usize::MAX);
                    *next_cost = (*next_cost).min(cost + distance);
                }
            }
        }
        costs = next_costs;
    }
    costs.into_values().min()
}

fn part_one(input: &str) -> usize {
    input
        .split("\n\n")
        .map(|region| fewest_moves(region).unwrap_or_default())
        .product()
}

fn part_two(_input: &str) -> usize {
    todo!("solve part two")
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("#######\n#S.@S@#\n#######", 3)]
    #[case(
        "###################\n#@#...#@....#@....#\n#.#.#.#.###.#.#####\n#...#.#.#.#.#.#...#\n#.#####.#.#.#.#.#.#\n#....S#...#S#...#S#\n###################",
        28
    )]
    #[case(
        "###################\n#@#...#@....#@....#\n#.#.#.#.###.#.#####\n#...#.#.#.#.#.#...#\n#.#####.#.#.#.#.#.#\n#....S#...#S#...#S#\n###################\n\n#########################\n#@..#.#@....#@..#.#@....#\n#.###.#.#####.#.#.#####.#\n#.....#.#...#.#.#.#.#...#\n#####.#.#.###.###.#.#.###\n#....S#....S#....S#....S#\n#########################\n\n#########################\n#@..#...#@....#.#@......#\n#.#.#.#.#.#####.#.#.#####\n#.#...#.#.#.....#.#.....#\n#.#######.#.###.#.#####.#\n#...#...#.#...#.#.#...#.#\n#.#.#.###.###.#.#.###.#.#\n#.#....S#.....#S#...#..S#\n#########################",
        48384
    )]
    fn test_part_one(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part_one(input), expected);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(""), 0);
    }
}
