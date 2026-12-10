use std::cmp::Reverse;
use std::collections::hash_map::Entry;
use std::collections::{BinaryHeap, HashMap, VecDeque};

type Position = (usize, usize);

fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::solve(part_one, part_two)
}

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

fn open_neighbors(grid: &[&[u8]], (row, column): Position) -> [Option<Position>; 4] {
    [
        row.checked_sub(1).map(|row| (row, column)),
        Some((row, column + 1)),
        Some((row + 1, column)),
        column.checked_sub(1).map(|column| (row, column)),
    ]
    .map(|neighbor| {
        neighbor.filter(|&(row, column)| {
            grid.get(row)
                .and_then(|line| line.get(column))
                .is_some_and(|&tile| tile != b'#')
        })
    })
}

fn distances(grid: &[&[u8]], start: Position) -> HashMap<Position, usize> {
    let mut distances = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([(start, 0)]);
    while let Some((position, distance)) = queue.pop_front() {
        for neighbor in open_neighbors(grid, position).into_iter().flatten() {
            if let Entry::Vacant(entry) = distances.entry(neighbor) {
                entry.insert(distance + 1);
                queue.push_back((neighbor, distance + 1));
            }
        }
    }
    distances
}

fn cheapest_shelter_pairing(region: &str) -> Option<usize> {
    let grid: Vec<&[u8]> = region.lines().map(str::as_bytes).collect();
    let shelters = positions(&grid, b'S');
    let mut cost_by_taken_shelters: HashMap<u32, usize> = HashMap::from([(0, 0)]);
    for robot in positions(&grid, b'@') {
        let distances = distances(&grid, robot);
        let mut next_costs = HashMap::new();
        for (taken, cost) in cost_by_taken_shelters {
            for (index, shelter) in shelters.iter().enumerate() {
                let shelter_bit = 1 << index;
                if taken & shelter_bit == 0
                    && let Some(distance) = distances.get(shelter)
                {
                    let next_cost = next_costs.entry(taken | shelter_bit).or_insert(usize::MAX);
                    *next_cost = (*next_cost).min(cost + distance);
                }
            }
        }
        cost_by_taken_shelters = next_costs;
    }
    cost_by_taken_shelters.into_values().min()
}

struct SingleRobotMaze {
    cell_after_instruction: Vec<[usize; 4]>,
    start: usize,
    shelter: usize,
}

impl SingleRobotMaze {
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
            cell_after_instruction: cells
                .iter()
                .enumerate()
                .map(|(cell, &position)| {
                    open_neighbors(grid, position).map(|neighbor| {
                        neighbor
                            .and_then(|neighbor| indices.get(&neighbor).copied())
                            .unwrap_or(cell)
                    })
                })
                .collect(),
            start: only(b'@')?,
            shelter: only(b'S')?,
        })
    }

    fn cells_leading_to(&self) -> Vec<[Vec<usize>; 4]> {
        let mut sources = vec![[const { Vec::new() }; 4]; self.cell_after_instruction.len()];
        for (cell, targets) in self.cell_after_instruction.iter().enumerate() {
            for (instruction, &target) in targets.iter().enumerate() {
                sources[target][instruction].push(cell);
            }
        }
        sources
    }
}

fn fewest_pair_instructions(
    first: &SingleRobotMaze,
    second: &SingleRobotMaze,
) -> Vec<Vec<Option<usize>>> {
    let first_sources = first.cells_leading_to();
    let second_sources = second.cells_leading_to();
    let mut instruction_counts =
        vec![vec![None; second.cell_after_instruction.len()]; first.cell_after_instruction.len()];
    instruction_counts[first.shelter][second.shelter] = Some(0);
    let mut queue = VecDeque::from([(first.shelter, second.shelter, 0)]);
    while let Some((first_cell, second_cell, instruction_count)) = queue.pop_front() {
        for (first_cells, second_cells) in first_sources[first_cell]
            .iter()
            .zip(&second_sources[second_cell])
        {
            for &first_source in first_cells {
                for &second_source in second_cells {
                    let known = &mut instruction_counts[first_source][second_source];
                    if known.is_none() {
                        *known = Some(instruction_count + 1);
                        queue.push_back((first_source, second_source, instruction_count + 1));
                    }
                }
            }
        }
    }
    instruction_counts
}

fn fewest_broadcasts(region: &str) -> Option<usize> {
    let grid: Vec<&[u8]> = region.lines().map(str::as_bytes).collect();
    let mazes: Vec<SingleRobotMaze> = positions(&grid, b'@')
        .into_iter()
        .map(|robot| SingleRobotMaze::new(&grid, robot))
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
                    (
                        first,
                        second,
                        fewest_pair_instructions(first_maze, second_maze),
                    )
                })
        })
        .collect();
    let slowest_pair_bound = |cells: &[usize]| {
        pairs
            .iter()
            .try_fold(0, |bound, (first, second, instruction_counts)| {
                Some(bound.max(instruction_counts[cells[*first]][cells[*second]]?))
            })
    };

    let start: Vec<usize> = mazes.iter().map(|maze| maze.start).collect();
    let shelters: Vec<usize> = mazes.iter().map(|maze| maze.shelter).collect();
    let mut fewest = HashMap::from([(start.clone(), 0)]);
    let mut queue = BinaryHeap::from([Reverse((slowest_pair_bound(&start)?, 0, start))]);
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
                .map(|(maze, &cell)| maze.cell_after_instruction[cell][instruction])
                .collect();
            let next_sent = sent + 1;
            if fewest
                .get(&next_cells)
                .is_none_or(|&known| next_sent < known)
                && let Some(bound) = slowest_pair_bound(&next_cells)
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
        .map(|region| cheapest_shelter_pairing(region).unwrap_or_default())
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
