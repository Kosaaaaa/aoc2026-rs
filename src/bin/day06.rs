use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet, VecDeque};

/// The lights that fix the grid's orientation, and where each one goes.
const ANCHORS: [(u32, Point); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

/// The light whose position part two asks for.
const TARGET: u32 = 2026;

type Point = (i64, i64);

fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::solve(part_one, part_two)
}

/// Every light mapped to the lights it is connected to, in both directions.
fn parse_connections(input: &str) -> HashMap<u32, HashSet<u32>> {
    let mut connections: HashMap<u32, HashSet<u32>> = HashMap::new();
    let lines = input.lines().filter_map(|line| {
        let (light, others) = line.split_once('-')?;
        Some((light.parse().ok()?, others))
    });
    for (light, others) in lines {
        for other in others.split(',').filter_map(|other| other.parse().ok()) {
            connections.entry(light).or_default().insert(other);
            connections.entry(other).or_default().insert(light);
        }
    }
    connections
}

/// The fewest connections from `start` to every light that it reaches.
fn distances(connections: &HashMap<u32, HashSet<u32>>, start: u32) -> HashMap<u32, i64> {
    let mut distances = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([(start, 0)]);
    while let Some((light, distance)) = queue.pop_front() {
        for &other in connections.get(&light).into_iter().flatten() {
            if let Entry::Vacant(entry) = distances.entry(other) {
                entry.insert(distance + 1);
                queue.push_back((other, distance + 1));
            }
        }
    }
    distances
}

/// The corners of the grid: the only lights with two connections.
fn corners(connections: &HashMap<u32, HashSet<u32>>) -> Vec<u32> {
    connections
        .iter()
        .filter(|(_, others)| others.len() == 2)
        .map(|(&corner, _)| corner)
        .collect()
}

/// Where every light sits in the grid, with a corner at `0,0` and one connection between
/// neighbors. The grid may come out rotated or flipped.
fn grid_coordinates(connections: &HashMap<u32, HashSet<u32>>) -> Option<HashMap<u32, Point>> {
    let corners = corners(connections);
    let first = *corners.first()?;
    let from_first = distances(connections, first);
    // The nearest other corner shares a side with the first one.
    let second = *corners
        .iter()
        .filter(|&&corner| corner != first)
        .min_by_key(|corner| from_first.get(corner).copied().unwrap_or(i64::MAX))?;
    let from_second = distances(connections, second);
    let width = *from_first.get(&second)?;
    // A light at `x,y` is `x + y` from the first corner and `width - x + y` from the second.
    Some(
        from_first
            .iter()
            .filter_map(|(&light, &distance)| {
                let x = i64::midpoint(distance - from_second.get(&light)?, width);
                Some((light, (x, distance - x)))
            })
            .collect(),
    )
}

/// `numerator / denominator`, if it is a whole number.
fn divide_exactly(numerator: i64, denominator: i64) -> Option<i64> {
    (numerator.checked_rem(denominator)? == 0).then_some(numerator / denominator)
}

/// Where `light` goes once the grid is rotated, flipped, scaled, and moved so that each light in
/// `anchors` sits at its position.
fn position(input: &str, anchors: [(u32, Point); 3], light: u32) -> Option<Point> {
    let coordinates = grid_coordinates(&parse_connections(input))?;
    let [
        (origin, (origin_x, origin_y)),
        (first, (first_x, first_y)),
        (second, (second_x, second_y)),
    ] = anchors;
    let &(grid_origin_x, grid_origin_y) = coordinates.get(&origin)?;
    let offset = |light| {
        coordinates
            .get(&light)
            .map(|&(x, y)| (x - grid_origin_x, y - grid_origin_y))
    };
    let (first_grid_x, first_grid_y) = offset(first)?;
    let (second_grid_x, second_grid_y) = offset(second)?;
    let (light_grid_x, light_grid_y) = offset(light)?;
    // Write the light's offset as a mix of the two anchor offsets (Cramer's rule), then apply the
    // same mix to the anchors' placed offsets. Dividing last keeps every step whole.
    let determinant = first_grid_x * second_grid_y - second_grid_x * first_grid_y;
    let first_weight = light_grid_x * second_grid_y - second_grid_x * light_grid_y;
    let second_weight = first_grid_x * light_grid_y - light_grid_x * first_grid_y;
    let x = divide_exactly(
        first_weight * (first_x - origin_x) + second_weight * (second_x - origin_x),
        determinant,
    )?;
    let y = divide_exactly(
        first_weight * (first_y - origin_y) + second_weight * (second_y - origin_y),
        determinant,
    )?;
    Some((origin_x + x, origin_y + y))
}

/// In a grid, the light farthest from any light is a corner, the only lights with two
/// connections. The middle light is the one whose farthest corner is nearest.
fn part_one(input: &str) -> u32 {
    let connections = parse_connections(input);
    let corners: Vec<_> = corners(&connections)
        .into_iter()
        .map(|corner| distances(&connections, corner))
        .collect();
    connections
        .keys()
        .copied()
        .min_by_key(|light| {
            corners
                .iter()
                .map(|distances| distances.get(light).copied().unwrap_or(i64::MAX))
                .max()
        })
        .unwrap_or_default()
}

fn part_two(input: &str) -> String {
    position(input, ANCHORS, TARGET)
        .map(|(x, y)| format!("{x},{y}"))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3", 6)]
    #[case(
        "1-2,6\n2-3,7\n3-4,8\n4-5,9\n5-10\n6-7,11\n7-8,12\n8-9,13\n9-10,14\n10-15\n11-12\n12-13\n13-14\n14-15",
        8
    )]
    fn test_part_one(#[case] input: &str, #[case] expected: u32) {
        assert_eq!(part_one(input), expected);
    }

    #[rstest]
    #[case(
        "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3",
        [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))],
        7,
        (12, 22)
    )]
    fn test_position(
        #[case] input: &str,
        #[case] anchors: [(u32, Point); 3],
        #[case] light: u32,
        #[case] expected: Point,
    ) {
        assert_eq!(position(input, anchors, light), Some(expected));
    }
}
