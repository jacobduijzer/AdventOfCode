pub(super) fn solve(part: u8, input: &str) -> Option<String> {
    match part {
        1 => Some(solve_part1(input).to_string()),
        2 => Some(solve_part2(input).to_string()),
        _ => None,
    }
}

pub fn solve_part1(input: &str) -> u64 {
    count_squares(input, false)
}

pub fn solve_part2(input: &str) -> usize {
    usize::try_from(count_squares(input, true)).expect("square count exceeds usize")
}

fn forest_map(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(|cell| match cell {
                    '#' => true,
                    '.' => false,
                    _ => panic!("Unknown map cell: {cell}"),
                })
                .collect()
        })
        .collect()
}

fn count_squares(input: &str, allow_rotation: bool) -> u64 {
    let grid = forest_map(input);
    let height = grid.len();
    let width = grid.first().map_or(0, Vec::len);
    let mut squares = 0;

    for row in 0..height {
        for column in 0..width {
            if !grid[row][column] {
                continue;
            }

            let rows_below = height - row - 1;
            let max_dx = rows_below.min(width - column - 1);
            for dx in 1..=max_dx {
                let max_dy = if allow_rotation {
                    column.min(rows_below - dx)
                } else {
                    0
                };
                for dy in 0..=max_dy {
                    if grid[row + dy][column + dx]
                        && grid[row + dx][column - dy]
                        && grid[row + dx + dy][column + dx - dy]
                    {
                        squares += 1;
                    }
                }
            }
        }
    }

    squares
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT_1: &str = "#...#
.....
.....
.....
#...#";

    const TEST_INPUT_2: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

    const TEST_INPUT_3: &str = "#######
#######
#######
#######
#######
#######
#######";

    const TEST_INPUT_4: &str = "#..#
.##.
.##.
#..#";

    // PART TWO SAMPLES
    const TEST_INPUT_5: &str = ".#...
....#
.....
#....
...#.";

    const TEST_INPUT_6: &str = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

    #[test]
    fn parse_forest_map() {
        assert_eq!(
            forest_map("#..\n.##\n"),
            vec![vec![true, false, false], vec![false, true, true]]
        );
    }

    #[test]
    fn parse_forest_map_empty() {
        assert!(forest_map("").is_empty());
    }

    #[test]
    fn parse_forest_map_crlf() {
        assert_eq!(forest_map("#.\r\n"), vec![vec![true, false]]);
    }

    #[test]
    fn part_1_small_examples() {
        assert_eq!(solve_part1(TEST_INPUT_1), 1);
        assert_eq!(solve_part1(TEST_INPUT_2), 1);
        assert_eq!(solve_part1(TEST_INPUT_3), 91);
        assert_eq!(solve_part1(TEST_INPUT_4), 2);
    }

    #[test]
    fn part_1_tilted_square() {
        assert_eq!(solve_part1(".#..\n...#\n#...\n..#."), 0);
    }

    #[test]
    fn part_1_other_examples() {
        let examples = [
            (".#..#\n.....\n.....\n.#..#\n.....", 1),
            (".....\n.....\n.##..\n.##..\n.....", 1),
            ("#...#\n.....\n..#.#\n.....\n#.#.#", 2),
            ("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#", 2),
            (".##..\n.##.#\n.....\n#.##.\n..##.", 2),
            ("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5),
            ("#####\n#####\n#####\n#####\n#####", 30),
        ];

        for (input, expected) in examples {
            assert_eq!(solve_part1(input), expected, "Map:\n{input}");
        }
    }

    #[test]
    fn part_1_edge_cases() {
        for input in ["", ".", "#", "####", "#\n#\n#", "..\n..", "##\n#."] {
            assert_eq!(solve_part1(input), 0, "Map:\n{input}");
        }

        assert_eq!(solve_part1("###\n###"), 2);
        assert_eq!(solve_part1("##\n##\n##"), 2);
    }

    #[test]
    fn part_2_examples() {
        assert_eq!(solve_part2(TEST_INPUT_5), 1);
        assert_eq!(solve_part2(TEST_INPUT_6), 6);
        assert_eq!(solve_part2(TEST_INPUT_3), 196);
    }
}
