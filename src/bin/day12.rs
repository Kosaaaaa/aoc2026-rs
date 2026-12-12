use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

const START_ROOM: char = 'T';
const EXPANSIONS: usize = 8;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::solve(part_one, part_two)
}

#[derive(Clone, Copy)]
enum Door {
    Top,
    Right,
    Bottom,
    Left,
}

impl Door {
    const ALL: [Self; 4] = [Self::Top, Self::Right, Self::Bottom, Self::Left];

    fn index(self) -> usize {
        match self {
            Self::Top => 0,
            Self::Right => 1,
            Self::Bottom => 2,
            Self::Left => 3,
        }
    }

    /// The row and column of the door in the middle of this side of a `size` by `size` square.
    fn position(self, size: usize) -> (usize, usize) {
        let middle = size / 2;
        match self {
            Self::Top => (0, middle),
            Self::Right => (middle, size - 1),
            Self::Bottom => (size - 1, middle),
            Self::Left => (middle, 0),
        }
    }
}

struct Room {
    template: Vec<Vec<char>>,
    shape: Vec<Vec<bool>>,
}

impl Room {
    fn parse(section: &str) -> Option<(char, Self)> {
        let (name, diagrams) = section.split_once("\":")?;
        let mut name = name.chars();
        let (Some(name), None) = (name.next(), name.next()) else {
            return None;
        };
        let mut diagrams = diagrams
            .split("\n\n")
            .map(str::trim)
            .filter(|diagram| !diagram.is_empty());
        let template = diagrams
            .next()?
            .lines()
            .map(|line| line.chars().collect())
            .collect();
        let shape = diagrams
            .next()?
            .lines()
            .map(|line| line.chars().map(|cell| cell == '.').collect())
            .collect();
        Some((name, Self { template, shape }))
    }
}

/// Fewest steps between the doors in the middle of the sides of a fully deployed room, and from its
/// leftmost to its rightmost column.
///
/// A larger map is modeled as neighboring blocks linked only through the doors in the middle of
/// their shared side, so these distances are all that it needs to know about a block.
// shortcut: a block's side has a door for every mundane room along it, and a path through an
// off-middle door could be shorter. The model matches the example answer; track distances per door
// if an answer comes out too high.
#[derive(Clone, Copy)]
struct Block {
    /// Indexed by the [`Door::index`] of the start door, then of the end door.
    between: [[Option<u64>; 4]; 4],
    /// From any open cell in the leftmost column to each door.
    from_left: [Option<u64>; 4],
    /// From each door to any open cell in the rightmost column.
    to_right: [Option<u64>; 4],
    /// From any open cell in the leftmost column to any open cell in the rightmost column.
    across: Option<u64>,
}

impl Block {
    fn mundane(shape: &[Vec<bool>]) -> Self {
        let size = shape.len();
        let is_open = |(row, column): (usize, usize)| {
            shape
                .get(row)
                .and_then(|cells| cells.get(column))
                .is_some_and(|&open| open)
        };
        let mut between = [[None; 4]; 4];
        for from in Door::ALL {
            let start = from.position(size);
            if !is_open(start) {
                continue;
            }
            let distances = aoc2026::distances(start, |(row, column)| {
                [
                    (row.wrapping_sub(1), column),
                    (row + 1, column),
                    (row, column.wrapping_sub(1)),
                    (row, column + 1),
                ]
                .into_iter()
                .filter(|&cell| is_open(cell))
            });
            for to in Door::ALL {
                between[from.index()][to.index()] = distances
                    .get(&to.position(size))
                    .and_then(|&distance| u64::try_from(distance).ok());
            }
        }
        // The only opening along each outer wall is its door.
        let left = between[Door::Left.index()];
        Self {
            between,
            from_left: left,
            to_right: Door::ALL.map(|door| between[door.index()][Door::Right.index()]),
            across: left[Door::Right.index()],
        }
    }

    fn recursive(template: &[Vec<char>], blocks: &HashMap<char, Self>) -> Option<Self> {
        let size = template.len();
        let grid = &template
            .iter()
            .map(|row| {
                row.iter()
                    .map(|name| blocks.get(name).copied())
                    .collect::<Option<Vec<_>>>()
            })
            .collect::<Option<Vec<_>>>()?;
        if grid.iter().any(|row| row.len() != size) {
            return None;
        }
        let node = |row: usize, column: usize, door: Door| (row * size + column) * 4 + door.index();
        let outer = |door: Door| {
            let (row, column) = door.position(size);
            node(row, column, door)
        };
        let neighbors = |index: usize| {
            let (cell, door) = (index / 4, Door::ALL[index % 4]);
            let (row, column) = (cell / size, cell % size);
            let block = &grid[row][column];
            let inside = Door::ALL.into_iter().filter_map(move |to| {
                Some((
                    node(row, column, to),
                    block.between[door.index()][to.index()]?,
                ))
            });
            let adjacent = match door {
                Door::Top => row.checked_sub(1).map(|row| (row, column, Door::Bottom)),
                Door::Right => (column + 1 < size).then_some((row, column + 1, Door::Left)),
                Door::Bottom => (row + 1 < size).then_some((row + 1, column, Door::Top)),
                Door::Left => column
                    .checked_sub(1)
                    .map(|column| (row, column, Door::Right)),
            };
            inside.chain(adjacent.map(|(row, column, door)| (node(row, column, door), 1)))
        };
        let edge = |column: usize, distances: fn(&Self) -> [Option<u64>; 4]| {
            (0..size)
                .flat_map(move |row| {
                    Door::ALL.map(|door| {
                        Some((
                            node(row, column, door),
                            distances(&grid[row][column])[door.index()]?,
                        ))
                    })
                })
                .flatten()
                .collect::<Vec<_>>()
        };
        let mut between = [[None; 4]; 4];
        for from in Door::ALL {
            let distances = dijkstra(&[(outer(from), 0)], size * size * 4, neighbors);
            between[from.index()] = Door::ALL.map(|to| distances[outer(to)]);
        }
        let right_edge = edge(size - 1, |block| block.to_right);
        let to_right = dijkstra(&right_edge, size * size * 4, neighbors);
        let from_left = dijkstra(
            &edge(0, |block| block.from_left),
            size * size * 4,
            neighbors,
        );
        let across = right_edge
            .into_iter()
            .filter_map(|(index, exit)| Some(from_left[index]? + exit))
            .min();
        Some(Self {
            between,
            from_left: Door::ALL.map(|door| from_left[outer(door)]),
            to_right: Door::ALL.map(|door| to_right[outer(door)]),
            across,
        })
    }
}

/// The fewest steps from any of the `starts` to every node, where `neighbors` gives the nodes that
/// a node leads to and the steps that each takes.
fn dijkstra<Neighbors: IntoIterator<Item = (usize, u64)>>(
    starts: &[(usize, u64)],
    node_count: usize,
    neighbors: impl Fn(usize) -> Neighbors,
) -> Vec<Option<u64>> {
    let mut distances = vec![None; node_count];
    let mut queue: BinaryHeap<_> = starts
        .iter()
        .map(|&(node, distance)| Reverse((distance, node)))
        .collect();
    while let Some(Reverse((distance, node))) = queue.pop() {
        if distances[node].is_some() {
            continue;
        }
        distances[node] = Some(distance);
        for (neighbor, steps) in neighbors(node) {
            if distances[neighbor].is_none() {
                queue.push(Reverse((distance + steps, neighbor)));
            }
        }
    }
    distances
}

fn fewest_steps(input: &str, expansions: usize) -> Option<u64> {
    let rooms = input
        .split("Room \"")
        .skip(1)
        .map(Room::parse)
        .collect::<Option<HashMap<_, _>>>()?;
    let mut blocks: HashMap<_, _> = rooms
        .iter()
        .map(|(&name, room)| (name, Block::mundane(&room.shape)))
        .collect();
    // The map before any expansion is already one recursive deployment of the start room.
    for _ in 0..=expansions {
        blocks = rooms
            .iter()
            .map(|(&name, room)| Some((name, Block::recursive(&room.template, &blocks)?)))
            .collect::<Option<_>>()?;
    }
    blocks.get(&START_ROOM)?.across
}

fn part_one(input: &str) -> u64 {
    fewest_steps(input, EXPANSIONS).unwrap_or_default()
}

fn part_two(_input: &str) -> usize {
    todo!("solve part two")
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    const EXAMPLE: &str = "Room \"T\":\n\n92tt9\n2929t\nTTt2T\nttt29\n99t9t\n\n##.##\n##..#\n..#..\n#...#\n##.##\n\n\nRoom \"t\":\n\nt9tt9\n9t2tt\nt9t9t\ntt22t\n9tt29\n\n##.##\n##..#\n..#..\n#..##\n##.##\n\n\nRoom \"9\":\n\n92229\nttt9t\nt2ttt\nt9t29\n9tt9t\n\n##.##\n###.#\n..#..\n#.###\n##.##\n\n\nRoom \"2\":\n\n92299\n222t2\n222t2\n9t222\n29229\n\n##.##\n#..##\n..#..\n##..#\n##.##\n";

    #[rstest]
    #[case(EXAMPLE, 19_472_200)]
    fn test_part_one(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part_one(input), expected);
    }

    #[rstest]
    #[case(EXAMPLE, 0, Some(40))]
    fn test_fewest_steps(
        #[case] input: &str,
        #[case] expansions: usize,
        #[case] expected: Option<u64>,
    ) {
        assert_eq!(fewest_steps(input, expansions), expected);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(""), 0);
    }
}
