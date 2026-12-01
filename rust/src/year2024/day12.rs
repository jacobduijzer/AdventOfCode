use itertools::Itertools;

fn parse_garden_groups(input: &str) -> Vec<Vec<char>> {
    input
        .lines()
        .map(|line| line.chars().collect_vec())
        .collect()
}

pub fn solve_part1(input: &str) -> usize {
    let data = parse_garden_groups(input);



    0
}

pub fn solve_part2(input: &str) -> usize {
    let data = parse_garden_groups(input);

    1
}

#[cfg(test)]
mod tests {
    use rstest::*;
    use super::*;

    const TEST_DATA_1: &str = "AAAA
BBCD
BBCC
EEEC";

    #[test]
    fn parse_input_with_test_data_1() {
        let grid = parse_garden_groups(TEST_DATA_1);

        assert_eq!(grid.len(), 4);                  // Four rows
        assert!(grid.iter().all(|row| row.len() == 4)); // Four columns per row
        assert_eq!(grid[0][0], 'A');                // Top-left
        assert_eq!(grid[3][3], 'C');                // Bottom-right

        //assert_eq!(solve_part1(TEST_DATA_1), 140);
    }

}