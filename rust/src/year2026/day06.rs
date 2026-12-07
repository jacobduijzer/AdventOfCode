use std::collections::{HashMap, HashSet, VecDeque};

type Point = (i32, i32);

pub(super) fn solve(part: u8, input: &str) -> Option<String> {
    match part {
        1 => Some(solve_part1(input).to_string()),
        2 => Some(solve_part2(input)),
        _ => None,
    }
}

fn distances_from(start: u32, neighbors: &HashMap<u32, HashSet<u32>>) -> HashMap<u32, usize> {
    let mut distances = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);

    while let Some(id) = queue.pop_front() {
        let next_distance = distances[&id] + 1;

        for &neighbor in &neighbors[&id] {
            if !distances.contains_key(&neighbor) {
                distances.insert(neighbor, next_distance);
                queue.push_back(neighbor);
            }
        }
    }

    distances
}

fn parse_neighbors(input: &str) -> HashMap<u32, HashSet<u32>> {
    let mut neighbors: HashMap<u32, HashSet<u32>> = HashMap::new();

    for line in input.lines() {
        let (left, right) = line.split_once('-').expect("expected a dash");
        let id: u32 = left.parse().expect("invalid light ID");

        for value in right.split(',') {
            let neighbor: u32 = value.parse().expect("invalid neighbor ID");
            neighbors.entry(id).or_default().insert(neighbor);
            neighbors.entry(neighbor).or_default().insert(id);
        }
    }

    neighbors
}

fn corners(neighbors: &HashMap<u32, HashSet<u32>>) -> Vec<u32> {
    neighbors
        .iter()
        .filter_map(|(&id, adjacent)| (adjacent.len() == 2).then_some(id))
        .collect()
}

pub fn solve_part1(input: &str) -> usize {
    let neighbors = parse_neighbors(input);
    let corner_distances: Vec<_> = corners(&neighbors)
        .iter()
        .map(|&corner| distances_from(corner, &neighbors))
        .collect();

    let center_id = neighbors
        .keys()
        .copied()
        .find(|id| {
            let distance = corner_distances[0][id];
            corner_distances
                .iter()
                .skip(1)
                .all(|map| map[id] == distance)
        })
        .expect("expected a light equally far from all four corners");

    center_id as usize
}

pub fn solve_part2(input: &str) -> String {
    let (x, y) = locate_light(input, [(47, 30), (29, 59), (56, 35)], 2026);
    format!("{x},{y}")
}

fn locate_light(input: &str, anchors: [Point; 3], target: u32) -> Point {
    let neighbors = parse_neighbors(input);
    let mut corners = corners(&neighbors);
    let from_origin = distances_from(corners[0], &neighbors);
    // The nearest other corner is adjacent, even if the grid isn't square.
    corners.sort_unstable_by_key(|id| from_origin[id]);
    let x_corner = corners[1];
    let width = from_origin[&x_corner] as i32;
    let from_x_corner = distances_from(x_corner, &neighbors);

    let position = |id: u32| {
        let d0 = from_origin[&id] as i32;
        let dx = from_x_corner[&id] as i32;
        // The distances are x + y and (width - x) + y.
        let x = (d0 - dx + width) / 2;
        (x, d0 - x)
    };

    let (x1, y1) = position(1);
    let [anchor1, anchor2, anchor3] = anchors;
    for swap_axes in [false, true] {
        for sx in [-1, 1] {
            for sy in [-1, 1] {
                let align = |id| {
                    let (x, y) = position(id);
                    let (x, y) = (x - x1, y - y1);
                    let (x, y) = if swap_axes { (y, x) } else { (x, y) };
                    (anchor1.0 + sx * x, anchor1.1 + sy * y)
                };
                if align(2) == anchor2 && align(3) == anchor3 {
                    return align(target);
                }
            }
        }
    }

    panic!("no grid orientation matches the three anchors");
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_DATA_1: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn puzzle_example_1() {
        assert_eq!(solve_part1(TEST_DATA_1), 6);
    }

    #[test]
    fn puzzle_example_2() {
        let anchors = [(11, 20), (10, 22), (12, 20)];
        assert_eq!(locate_light(TEST_DATA_1, anchors, 7), (12, 22));
    }
}
