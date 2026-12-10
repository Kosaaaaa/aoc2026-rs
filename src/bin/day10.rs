use std::cmp::Reverse;
use std::collections::hash_map::Entry;
use std::collections::{BinaryHeap, HashMap, VecDeque};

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

/// The positions one step up, right, down, and left. A step off the top or left edge wraps to an
/// index that the grid does not have.
fn neighbors((row, column): Position) -> [Position; 4] {
    [
        (row.wrapping_sub(1), column),
        (row, column + 1),
        (row + 1, column),
        (row, column.wrapping_sub(1)),
    ]
}

/// The fewest moves from `start` to every position that it reaches.
fn distances(grid: &[&[u8]], start: Position) -> HashMap<Position, usize> {
    let mut distances = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([(start, 0)]);
    while let Some((position, distance)) = queue.pop_front() {
        for (row, column) in neighbors(position) {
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

/// The part of a region that one robot can reach. Its cells are numbered from zero.
struct Maze {
    /// The cell that each instruction leads to, by cell. It is the same cell if a crystal blocks
    /// the robot.
    moves: Vec<[usize; 4]>,
    start: usize,
    shelter: usize,
}

impl Maze {
    /// Returns `None` unless the robot at `start` can reach exactly one shelter and no other robot.
    // shortcut: robots never meet, so nothing models one blocking another. Add that if a region
    // puts two robots in the same maze.
    fn new(grid: &[&[u8]], start: Position) -> Option<Self> {
        let cells: Vec<Position> = distances(grid, start).into_keys().collect();
        let indices: HashMap<Position, usize> = cells.iter().copied().zip(0..).collect();
        let only = |tile| {
            let mut found = positions(grid, tile)
                .into_iter()
                .filter_map(|position| indices.get(&position).copied());
            found.next().filter(|_| found.next().is_none())
        };
        Some(Self {
            moves: cells
                .iter()
                .enumerate()
                .map(|(cell, &position)| {
                    neighbors(position)
                        .map(|neighbor| indices.get(&neighbor).copied().unwrap_or(cell))
                })
                .collect(),
            start: only(b'@')?,
            shelter: only(b'S')?,
        })
    }

    /// The cells from which each instruction leads to a cell, by that cell.
    fn sources(&self) -> Vec<[Vec<usize>; 4]> {
        let mut sources = vec![[const { Vec::new() }; 4]; self.moves.len()];
        for (cell, targets) in self.moves.iter().enumerate() {
            for (instruction, &target) in targets.iter().enumerate() {
                sources[target][instruction].push(cell);
            }
        }
        sources
    }
}

/// The fewest instructions that bring two robots to their shelters, by the cells they start from.
/// It is `None` where no instructions do.
fn pair_distances(first: &Maze, second: &Maze) -> Vec<Vec<Option<usize>>> {
    let first_sources = first.sources();
    let second_sources = second.sources();
    let mut distances = vec![vec![None; second.moves.len()]; first.moves.len()];
    distances[first.shelter][second.shelter] = Some(0);
    let mut queue = VecDeque::from([(first.shelter, second.shelter, 0)]);
    while let Some((first_cell, second_cell, distance)) = queue.pop_front() {
        for (first_cells, second_cells) in first_sources[first_cell]
            .iter()
            .zip(&second_sources[second_cell])
        {
            for &first_source in first_cells {
                for &second_source in second_cells {
                    let known = &mut distances[first_source][second_source];
                    if known.is_none() {
                        *known = Some(distance + 1);
                        queue.push_back((first_source, second_source, distance + 1));
                    }
                }
            }
        }
    }
    distances
}

/// The fewest broadcast instructions that put every robot of the region on a shelter at once, if
/// that is possible.
///
/// This is an A* search over the cells of all robots. No pair of robots can be done sooner than it
/// would be without the others, so the slowest pair bounds the instructions that remain.
fn fewest_broadcasts(region: &str) -> Option<usize> {
    let grid: Vec<&[u8]> = region.lines().map(str::as_bytes).collect();
    let mazes: Vec<Maze> = positions(&grid, b'@')
        .into_iter()
        .map(|robot| Maze::new(&grid, robot))
        .collect::<Option<_>>()?;
    let pairs: Vec<_> = mazes
        .iter()
        .enumerate()
        .flat_map(|(second, second_maze)| {
            mazes
                .iter()
                .enumerate()
                .take(second)
                .map(move |(first, first_maze)| {
                    (first, second, pair_distances(first_maze, second_maze))
                })
        })
        .collect();
    let remaining = |cells: &[usize]| {
        pairs
            .iter()
            .try_fold(0, |bound, (first, second, distances)| {
                Some(bound.max(distances[cells[*first]][cells[*second]]?))
            })
    };

    let start: Vec<usize> = mazes.iter().map(|maze| maze.start).collect();
    let shelters: Vec<usize> = mazes.iter().map(|maze| maze.shelter).collect();
    let mut fewest = HashMap::from([(start.clone(), 0)]);
    let mut queue = BinaryHeap::from([Reverse((remaining(&start)?, 0, start))]);
    while let Some(Reverse((_, sent, cells))) = queue.pop() {
        if cells == shelters {
            return Some(sent);
        }
        if fewest.get(&cells).is_some_and(|&known| known < sent) {
            continue;
        }
        for instruction in 0..4 {
            let next_cells: Vec<usize> = mazes
                .iter()
                .zip(&cells)
                .map(|(maze, &cell)| maze.moves[cell][instruction])
                .collect();
            let next_sent = sent + 1;
            if fewest
                .get(&next_cells)
                .is_none_or(|&known| next_sent < known)
                && let Some(bound) = remaining(&next_cells)
            {
                fewest.insert(next_cells.clone(), next_sent);
                queue.push(Reverse((next_sent + bound, next_sent, next_cells)));
            }
        }
    }
    None
}

fn part_one(input: &str) -> usize {
    input
        .split("\n\n")
        .map(|region| fewest_moves(region).unwrap_or_default())
        .product()
}

fn part_two(input: &str) -> usize {
    input
        .split("\n\n")
        .map(|region| fewest_broadcasts(region).unwrap_or_default())
        .product()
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

    #[rstest]
    #[case("#####\n#@.S#\n#####", 2)]
    #[case(
        "###################\n#@#...#@....#@....#\n#.#.#.#.###.#.#####\n#...#.#.#.#.#.#...#\n#.#####.#.#.#.#.#.#\n#....S#...#S#...#S#\n###################",
        21
    )]
    #[case(
        "###################\n#@#...#@....#@....#\n#.#.#.#.###.#.#####\n#...#.#.#.#.#.#...#\n#.#####.#.#.#.#.#.#\n#....S#...#S#...#S#\n###################\n\n#########################\n#@..#.#@....#@..#.#@....#\n#.###.#.#####.#.#.#####.#\n#.....#.#...#.#.#.#.#...#\n#####.#.#.###.###.#.#.###\n#....S#....S#....S#....S#\n#########################\n\n#########################\n#@..#...#@....#.#@......#\n#.#.#.#.#.#####.#.#.#####\n#.#...#.#.#.....#.#.....#\n#.#######.#.###.#.#####.#\n#...#...#.#...#.#.#...#.#\n#.#.#.###.###.#.#.###.#.#\n#.#....S#.....#S#...#..S#\n#########################",
        11424
    )]
    fn test_part_two(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part_two(input), expected);
    }
}
