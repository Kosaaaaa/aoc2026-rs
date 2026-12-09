#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    Up,
    Right,
    Down,
    Left,
}

impl Direction {
    const ALL: [Self; 4] = [Self::Up, Self::Right, Self::Down, Self::Left];

    fn step(self) -> (isize, isize) {
        match self {
            Self::Up => (-1, 0),
            Self::Right => (0, 1),
            Self::Down => (1, 0),
            Self::Left => (0, -1),
        }
    }

    fn opposite(self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Right => Self::Left,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Connection {
    Unknown,
    Connected,
    Disconnected,
}

impl From<bool> for Connection {
    fn from(connected: bool) -> Self {
        if connected {
            Self::Connected
        } else {
            Self::Disconnected
        }
    }
}

type Connections = [Connection; 4];

struct Shape {
    tile: u8,
    connections: [bool; 4],
    print_time: usize,
}

const SHAPES: [Shape; 6] = [
    Shape {
        tile: b'|',
        connections: [true, false, true, false],
        print_time: 2,
    },
    Shape {
        tile: b'-',
        connections: [false, true, false, true],
        print_time: 3,
    },
    Shape {
        tile: b'F',
        connections: [false, true, true, false],
        print_time: 5,
    },
    Shape {
        tile: b'7',
        connections: [false, false, true, true],
        print_time: 7,
    },
    Shape {
        tile: b'L',
        connections: [true, true, false, false],
        print_time: 11,
    },
    Shape {
        tile: b'J',
        connections: [true, false, false, true],
        print_time: 13,
    },
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::solve(part_one, part_two)
}

fn shape(tile: u8) -> Option<&'static Shape> {
    SHAPES.iter().find(|shape| shape.tile == tile)
}

fn count(cell: Connections, state: Connection) -> usize {
    cell.iter().filter(|&&other| other == state).count()
}

fn neighbor(
    grid: &[&[u8]],
    (row, column): (usize, usize),
    direction: Direction,
) -> Option<(usize, usize)> {
    let (row_step, column_step) = direction.step();
    let row = row.checked_add_signed(row_step)?;
    let column = column.checked_add_signed(column_step)?;
    let tile = grid.get(row)?.get(column)?;
    (*tile != b'#').then_some((row, column))
}

fn deduce(grid: &[&[u8]]) -> Vec<Vec<Connections>> {
    let mut connections: Vec<Vec<Connections>> = grid
        .iter()
        .map(|line| {
            line.iter()
                .map(|&tile| {
                    shape(tile).map_or([Connection::Unknown; 4], |shape| {
                        shape.connections.map(Connection::from)
                    })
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
                for (direction, connection) in Direction::ALL.into_iter().zip(cell.iter_mut()) {
                    if *connection == Connection::Unknown {
                        *connection = match neighbor(grid, (row, column), direction) {
                            Some((other_row, other_column)) => {
                                connections[other_row][other_column][direction.opposite() as usize]
                            }
                            None => Connection::Disconnected,
                        };
                    }
                }
                let connected = count(cell, Connection::Connected);
                let disconnected = count(cell, Connection::Disconnected);
                if connected == 2 || disconnected == 2 {
                    for connection in cell
                        .iter_mut()
                        .filter(|state| **state == Connection::Unknown)
                    {
                        *connection = Connection::from(disconnected == 2);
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

#[derive(Clone)]
struct Circuit<'a> {
    grid: &'a [&'a [u8]],
    connections: Vec<Vec<Connections>>,
    other_end: Vec<Vec<(usize, usize)>>,
    traces: usize,
    links: usize,
}

impl<'a> Circuit<'a> {
    fn new(grid: &'a [&'a [u8]]) -> Option<Self> {
        let mut circuit = Self {
            grid,
            connections: grid
                .iter()
                .map(|line| {
                    line.iter()
                        .map(|&tile| {
                            if tile == b'#' {
                                [Connection::Disconnected; 4]
                            } else {
                                [Connection::Unknown; 4]
                            }
                        })
                        .collect()
                })
                .collect(),
            other_end: grid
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
                if let Some(shape) = shape(tile) {
                    for (direction, &value) in Direction::ALL.iter().zip(&shape.connections) {
                        circuit.link((row, column), *direction, value, &mut queue)?;
                    }
                }
                queue.push((row, column));
            }
        }
        circuit.propagate(&mut queue)?;
        Some(circuit)
    }

    fn connection(&self, (row, column): (usize, usize), direction: Direction) -> Connection {
        self.connections[row][column][direction as usize]
    }

    fn set_connection(
        &mut self,
        (row, column): (usize, usize),
        direction: Direction,
        state: Connection,
    ) {
        self.connections[row][column][direction as usize] = state;
    }

    fn degree(&self, (row, column): (usize, usize)) -> usize {
        count(self.connections[row][column], Connection::Connected)
    }

    fn link(
        &mut self,
        position: (usize, usize),
        direction: Direction,
        value: bool,
        queue: &mut Vec<(usize, usize)>,
    ) -> Option<()> {
        let state = Connection::from(value);
        match self.connection(position, direction) {
            Connection::Unknown => {}
            existing @ (Connection::Connected | Connection::Disconnected) => {
                return (existing == state).then_some(());
            }
        }
        let Some(other) = neighbor(self.grid, position, direction) else {
            if value {
                return None;
            }
            self.set_connection(position, direction, state);
            queue.push(position);
            return Some(());
        };
        let mut joined_ends = None;
        if value {
            if self.degree(position) == 2 || self.degree(other) == 2 {
                return None;
            }
            let first_end = self.other_end[position.0][position.1];
            let second_end = self.other_end[other.0][other.1];
            if first_end == other {
                if self.links + 1 != self.traces {
                    return None;
                }
            } else {
                self.other_end[first_end.0][first_end.1] = second_end;
                self.other_end[second_end.0][second_end.1] = first_end;
                joined_ends = Some((first_end, second_end));
            }
            self.links += 1;
        }
        self.set_connection(position, direction, state);
        self.set_connection(other, direction.opposite(), state);
        queue.push(position);
        queue.push(other);
        if let Some(ends) = joined_ends {
            self.forbid_closing(ends, queue)?;
        }
        Some(())
    }

    fn forbid_closing(
        &mut self,
        (first_end, second_end): ((usize, usize), (usize, usize)),
        queue: &mut Vec<(usize, usize)>,
    ) -> Option<()> {
        let is_last_link = self.links + 1 >= self.traces;
        if !is_last_link
            && let Some(direction) = Direction::ALL
                .into_iter()
                .find(|&direction| neighbor(self.grid, first_end, direction) == Some(second_end))
            && self.connection(first_end, direction) != Connection::Connected
        {
            self.link(first_end, direction, false, queue)?;
        }
        Some(())
    }

    fn propagate(&mut self, queue: &mut Vec<(usize, usize)>) -> Option<()> {
        while let Some((row, column)) = queue.pop() {
            let cell = self.connections[row][column];
            let connected = count(cell, Connection::Connected);
            let disconnected = count(cell, Connection::Disconnected);
            if connected > 2 || disconnected > 2 {
                return None;
            }
            if connected == 2 || disconnected == 2 {
                for (direction, state) in Direction::ALL.into_iter().zip(cell) {
                    if state == Connection::Unknown {
                        self.link((row, column), direction, disconnected == 2, queue)?;
                    }
                }
            }
        }
        Some(())
    }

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
        let mut reached_count = 0;
        while let Some((row, column)) = stack.pop() {
            if reached[row][column] {
                continue;
            }
            reached[row][column] = true;
            reached_count += 1;
            for (direction, state) in Direction::ALL
                .into_iter()
                .zip(self.connections[row][column])
            {
                if state != Connection::Disconnected
                    && let Some(other) = neighbor(self.grid, (row, column), direction)
                {
                    stack.push(other);
                }
            }
        }
        reached_count == self.traces
    }

    fn probe(&mut self) -> Option<()> {
        let mut changed = true;
        while changed {
            changed = false;
            for row in 0..self.grid.len() {
                for column in 0..self.connections[row].len() {
                    for direction in [Direction::Right, Direction::Down] {
                        if self.connection((row, column), direction) != Connection::Unknown {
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

    fn choice(&self) -> Option<((usize, usize), Direction)> {
        let unknowns = self.connections.iter().enumerate().flat_map(|(row, line)| {
            (0..line.len()).filter_map(move |column| {
                let direction = Direction::ALL.into_iter().find(|&direction| {
                    self.connection((row, column), direction) == Connection::Unknown
                })?;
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

fn print_time(connections: &[Vec<Connections>]) -> usize {
    connections
        .iter()
        .enumerate()
        .flat_map(|(row, line)| {
            line.iter().enumerate().filter_map(move |(column, cell)| {
                let shape = SHAPES
                    .iter()
                    .find(|shape| shape.connections.map(Connection::from) == *cell)?;
                Some(shape.print_time * (1 + row + 1000 * column))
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
    fn test_choice(#[case] input: &str, #[case] expected: Option<((usize, usize), Direction)>) {
        let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
        let circuit = Circuit::new(&grid);
        assert!(circuit.is_some());
        assert_eq!(circuit.as_ref().and_then(Circuit::choice), expected);
    }
}
