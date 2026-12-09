/// Row and column steps to the neighbor in each direction: up, right, down, left. The opposite of
/// direction `d` is `(d + 2) % 4`.
const DIRECTIONS: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];

/// Each trace tile, the directions it connects to (in [`DIRECTIONS`] order), and its base print
/// time in microseconds.
const SHAPES: [(u8, [bool; 4], usize); 6] = [
    (b'|', [true, false, true, false], 2),
    (b'-', [false, true, false, true], 3),
    (b'F', [false, true, true, false], 5),
    (b'7', [false, false, true, true], 7),
    (b'L', [true, true, false, false], 11),
    (b'J', [true, false, false, true], 13),
];

/// Whether a tile connects in each direction, where `None` is not known yet.
type Connections = [Option<bool>; 4];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::solve(part_one, part_two)
}

/// The position next to `(row, column)` in `direction`, if it is on the board and not an
/// obstruction.
fn neighbor(grid: &[&[u8]], row: usize, column: usize, direction: usize) -> Option<(usize, usize)> {
    let (row_step, column_step) = DIRECTIONS.get(direction)?;
    let row = row.checked_add_signed(*row_step)?;
    let column = column.checked_add_signed(*column_step)?;
    let tile = grid.get(row)?.get(column)?;
    (*tile != b'#').then_some((row, column))
}

/// The connections of every tile after repeatedly applying two rules until nothing changes: a
/// tile connects to a neighbor exactly when that neighbor connects back, and every trace connects
/// in exactly two directions.
fn deduce(grid: &[&[u8]]) -> Vec<Vec<Connections>> {
    let mut connections: Vec<Vec<Connections>> = grid
        .iter()
        .map(|line| {
            line.iter()
                .map(|&tile| {
                    SHAPES
                        .iter()
                        .find(|(shape, _, _)| *shape == tile)
                        .map_or([None; 4], |(_, directions, _)| directions.map(Some))
                })
                .collect()
        })
        .collect();
    let mut changed = true;
    while changed {
        changed = false;
        for (row, line) in grid.iter().enumerate() {
            for (column, &tile) in line.iter().enumerate() {
                if tile == b'#' {
                    continue;
                }
                let mut cell = connections[row][column];
                for (direction, connection) in cell.iter_mut().enumerate() {
                    if connection.is_none() {
                        *connection = match neighbor(grid, row, column, direction) {
                            Some((other_row, other_column)) => {
                                connections[other_row][other_column][(direction + 2) % 4]
                            }
                            None => Some(false),
                        };
                    }
                }
                let connected = cell.iter().filter(|&&state| state == Some(true)).count();
                let disconnected = cell.iter().filter(|&&state| state == Some(false)).count();
                if connected == 2 || disconnected == 2 {
                    for connection in cell.iter_mut().filter(|state| state.is_none()) {
                        *connection = Some(disconnected == 2);
                    }
                }
                if cell != connections[row][column] {
                    connections[row][column] = cell;
                    changed = true;
                }
            }
        }
    }
    connections
}

/// A board whose damaged traces are being repaired into one closed loop through every trace.
#[derive(Clone)]
struct Circuit<'a> {
    grid: &'a [&'a [u8]],
    connections: Vec<Vec<Connections>>,
    /// For a tile at the end of a chain of linked traces, the tile at the chain's other end. An
    /// unlinked tile is its own other end.
    ends: Vec<Vec<(usize, usize)>>,
    traces: usize,
    links: usize,
}

impl<'a> Circuit<'a> {
    /// The board with its undamaged traces linked and every forced connection deduced, or `None`
    /// if the board cannot form a loop.
    fn new(grid: &'a [&'a [u8]]) -> Option<Self> {
        let mut circuit = Self {
            grid,
            connections: grid
                .iter()
                .map(|line| {
                    line.iter()
                        .map(|&tile| {
                            if tile == b'#' {
                                [Some(false); 4]
                            } else {
                                [None; 4]
                            }
                        })
                        .collect()
                })
                .collect(),
            ends: grid
                .iter()
                .enumerate()
                .map(|(row, line)| (0..line.len()).map(|column| (row, column)).collect())
                .collect(),
            traces: grid
                .iter()
                .flat_map(|line| line.iter())
                .filter(|&&tile| tile != b'#')
                .count(),
            links: 0,
        };
        let mut queue = Vec::new();
        for (row, line) in grid.iter().enumerate() {
            for (column, &tile) in line.iter().enumerate() {
                if tile == b'#' {
                    continue;
                }
                if let Some((_, directions, _)) = SHAPES.iter().find(|(shape, _, _)| *shape == tile)
                {
                    for (direction, &value) in directions.iter().enumerate() {
                        circuit.link((row, column), direction, value, &mut queue)?;
                    }
                }
                queue.push((row, column));
            }
        }
        circuit.propagate(&mut queue)?;
        Some(circuit)
    }

    fn degree(&self, (row, column): (usize, usize)) -> usize {
        self.connections[row][column]
            .iter()
            .filter(|&&state| state == Some(true))
            .count()
    }

    /// Records whether the tile at `position` connects in `direction`, and queues the tiles whose
    /// deductions may change. Returns `None` if that breaks a rule: a tile with three connections,
    /// a connection off the board or into an obstruction, or a loop that leaves traces out.
    fn link(
        &mut self,
        position: (usize, usize),
        direction: usize,
        value: bool,
        queue: &mut Vec<(usize, usize)>,
    ) -> Option<()> {
        let (row, column) = position;
        if let Some(existing) = self.connections[row][column][direction] {
            return (existing == value).then_some(());
        }
        let Some(other) = neighbor(self.grid, row, column, direction) else {
            if value {
                return None;
            }
            self.connections[row][column][direction] = Some(false);
            queue.push(position);
            return Some(());
        };
        let mut joined_ends = None;
        if value {
            if self.degree(position) == 2 || self.degree(other) == 2 {
                return None;
            }
            let first_end = self.ends[row][column];
            let second_end = self.ends[other.0][other.1];
            if first_end == other {
                if self.links + 1 != self.traces {
                    return None;
                }
            } else {
                self.ends[first_end.0][first_end.1] = second_end;
                self.ends[second_end.0][second_end.1] = first_end;
                joined_ends = Some((first_end, second_end));
            }
            self.links += 1;
        }
        self.connections[row][column][direction] = Some(value);
        self.connections[other.0][other.1][(direction + 2) % 4] = Some(value);
        queue.push(position);
        queue.push(other);
        // Linking the two ends of one chain closes a loop, which is only allowed as the last link.
        // A chain of one link has its ends linked already.
        if let Some((first_end, second_end)) = joined_ends
            && (first_end, second_end) != (position, other)
            && self.links + 1 < self.traces
            && let Some(direction) = (0..4).find(|&direction| {
                neighbor(self.grid, first_end.0, first_end.1, direction) == Some(second_end)
            })
        {
            self.link(first_end, direction, false, queue)?;
        }
        Some(())
    }

    /// Applies the rule that every trace connects in exactly two directions to the queued tiles
    /// until nothing changes. Returns `None` if a tile cannot have two connections.
    fn propagate(&mut self, queue: &mut Vec<(usize, usize)>) -> Option<()> {
        while let Some((row, column)) = queue.pop() {
            let cell = self.connections[row][column];
            let connected = cell.iter().filter(|&&state| state == Some(true)).count();
            let disconnected = cell.iter().filter(|&&state| state == Some(false)).count();
            if connected > 2 || disconnected > 2 {
                return None;
            }
            if connected == 2 || disconnected == 2 {
                for (direction, state) in cell.iter().enumerate() {
                    if state.is_none() {
                        self.link((row, column), direction, disconnected == 2, queue)?;
                    }
                }
            }
        }
        Some(())
    }

    /// Whether every trace can still be reached from every other through connections that are
    /// not ruled out, which one loop through all traces needs.
    fn viable(&self) -> bool {
        let mut reached: Vec<Vec<bool>> = self
            .grid
            .iter()
            .map(|line| vec![false; line.len()])
            .collect();
        let start = self.grid.iter().enumerate().find_map(|(row, line)| {
            let column = line.iter().position(|&tile| tile != b'#')?;
            Some((row, column))
        });
        let mut stack: Vec<(usize, usize)> = start.into_iter().collect();
        let mut count = 0;
        while let Some((row, column)) = stack.pop() {
            if reached[row][column] {
                continue;
            }
            reached[row][column] = true;
            count += 1;
            for (direction, state) in self.connections[row][column].iter().enumerate() {
                if *state != Some(false)
                    && let Some(other) = neighbor(self.grid, row, column, direction)
                {
                    stack.push(other);
                }
            }
        }
        count == self.traces
    }

    /// Settles every unknown connection where one value breaks a rule after propagation, by
    /// giving it the other value, until no more can be settled. Returns `None` if both values
    /// break a rule.
    fn probe(&mut self) -> Option<()> {
        let mut changed = true;
        while changed {
            changed = false;
            for row in 0..self.grid.len() {
                for column in 0..self.connections[row].len() {
                    // Right and down reach every connection between two tiles once.
                    for direction in [1, 2] {
                        if self.connections[row][column][direction].is_some() {
                            continue;
                        }
                        for value in [true, false] {
                            let mut trial = self.clone();
                            let mut queue = Vec::new();
                            if trial
                                .link((row, column), direction, value, &mut queue)
                                .is_some()
                                && trial.propagate(&mut queue).is_some()
                                && trial.viable()
                            {
                                continue;
                            }
                            self.link((row, column), direction, !value, &mut queue)?;
                            self.propagate(&mut queue)?;
                            changed = true;
                            break;
                        }
                    }
                }
            }
        }
        self.viable().then_some(())
    }

    /// An unknown connection to guess, preferring the open end of a chain.
    fn choice(&self) -> Option<((usize, usize), usize)> {
        let unknowns = self.connections.iter().enumerate().flat_map(|(row, line)| {
            line.iter().enumerate().filter_map(move |(column, cell)| {
                let direction = cell.iter().position(Option::is_none)?;
                Some(((row, column), direction))
            })
        });
        let mut fallback = None;
        for (position, direction) in unknowns {
            if self.degree(position) == 1 {
                return Some((position, direction));
            }
            fallback = fallback.or(Some((position, direction)));
        }
        fallback
    }

    /// The board with every connection decided, trying both values of a connection whenever
    /// probing cannot settle any more.
    fn solve(mut self) -> Option<Self> {
        self.probe()?;
        let Some((position, direction)) = self.choice() else {
            return (self.links == self.traces).then_some(self);
        };
        let mut branch = self.clone();
        let mut queue = Vec::new();
        if branch.link(position, direction, true, &mut queue).is_some()
            && branch.propagate(&mut queue).is_some()
            && let Some(solved) = branch.solve()
        {
            return Some(solved);
        }
        let mut queue = Vec::new();
        self.link(position, direction, false, &mut queue)?;
        self.propagate(&mut queue)?;
        self.solve()
    }
}

/// The total print time of every tile whose shape is known.
fn print_time(connections: &[Vec<Connections>]) -> usize {
    connections
        .iter()
        .enumerate()
        .flat_map(|(row, line)| {
            line.iter().enumerate().filter_map(move |(column, cell)| {
                let (_, _, time) = SHAPES
                    .iter()
                    .find(|(_, directions, _)| directions.map(Some) == *cell)?;
                Some(time * (1 + row + 1000 * column))
            })
        })
        .sum()
}

fn part_one(input: &str) -> usize {
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    print_time(&deduce(&grid))
}

fn part_two(input: &str) -> usize {
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    Circuit::new(&grid)
        .and_then(Circuit::solve)
        .map_or(0, |circuit| print_time(&circuit.connections))
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("...#..\n......\nF...F.\nL..7..\n......\n...#..", 290_521)]
    #[case("F-7\n|#|\nL-J", 50104)]
    #[case(
        "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........",
        1_853_455
    )]
    fn test_part_one(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part_one(input), expected);
    }

    #[rstest]
    #[case("F7\nLJ", 20060)]
    #[case("...#..\n......\nF...F.\nL..7..\n......\n...#..", 662_985)]
    #[case(
        "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........",
        2_663_193
    )]
    fn test_part_two(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part_two(input), expected);
    }

    #[rstest]
    #[case("F-7\n|#|\nL-J", None)]
    fn test_choice(#[case] input: &str, #[case] expected: Option<((usize, usize), usize)>) {
        let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
        let circuit = Circuit::new(&grid);
        assert!(circuit.is_some());
        assert_eq!(circuit.as_ref().and_then(Circuit::choice), expected);
    }
}
