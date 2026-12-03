fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::solve(part_one, part_two)
}
fn is_tree(grid: &[&[u8]], row: usize, column: usize) -> bool {
    grid.get(row).and_then(|line| line.get(column)) == Some(&b'#')
}

/// Like [`is_tree`], but a negative coordinate is off the grid and holds no tree.
fn is_tree_at(grid: &[&[u8]], row: isize, column: isize) -> bool {
    usize::try_from(row)
        .ok()
        .zip(usize::try_from(column).ok())
        .is_some_and(|(row, column)| is_tree(grid, row, column))
}

fn part_one(input: &str) -> usize {
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let mut count = 0;
    for (row, line) in grid.iter().enumerate() {
        let trees: Vec<usize> = line
            .iter()
            .enumerate()
            .filter(|&(_, &cell)| cell == b'#')
            .map(|(column, _)| column)
            .collect();

        // Each pair of trees in a row is the top edge of at most one square, whose side is their
        // distance, so the square exists when the row that distance below has both columns.
        for (index, &left) in trees.iter().enumerate() {
            for &right in trees.iter().skip(index + 1) {
                let bottom = row + right - left;
                if is_tree(&grid, bottom, left) && is_tree(&grid, bottom, right) {
                    count += 1;
                }
            }
        }
    }
    count
}

fn part_two(input: &str) -> usize {
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let trees: Vec<(isize, isize)> = grid
        .iter()
        .zip(0..)
        .flat_map(|(line, row)| {
            line.iter()
                .zip(0..)
                .filter(|&(&cell, _)| cell == b'#')
                .map(move |(_, column)| (row, column))
        })
        .collect();
    let mut count = 0;

    // Each pair of trees is an edge of at most one square on each side, found by turning the edge
    // a quarter turn. A square has four edges, so it is found four times.
    for (index, &(first_row, first_column)) in trees.iter().enumerate() {
        for &(second_row, second_column) in trees.iter().skip(index + 1) {
            let (row_step, column_step) = (second_row - first_row, second_column - first_column);
            for (row_offset, column_offset) in [(-column_step, row_step), (column_step, -row_step)]
            {
                if is_tree_at(&grid, first_row + row_offset, first_column + column_offset)
                    && is_tree_at(
                        &grid,
                        second_row + row_offset,
                        second_column + column_offset,
                    )
                {
                    count += 1;
                }
            }
        }
    }
    count / 4
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5)]
    #[case("#####\n#####\n#####\n#####\n#####", 30)]
    #[case("#..#\n.##.\n.##.\n#..#", 2)]
    fn test_part_one(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part_one(input), expected);
    }

    #[rstest]
    #[case(".#...\n....#\n.....\n#....\n...#.", 1)]
    #[case("....#..\n.......\n#......\n.......\n......#\n.......\n..#....", 1)]
    #[case("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..", 6)]
    #[case("#######\n#######\n#######\n#######\n#######\n#######\n#######", 196)]
    fn test_part_two(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part_two(input), expected);
    }
}
