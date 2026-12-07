use crate::year2026::day04::total_instructions;

pub(super) fn solve(part: u8, input: &str) -> Option<String> {
    match part {
        1 => Some(solve_part1(input).to_string()),
        2 => Some(solve_part2(input).to_string()),
        _ => None,
    }
}

pub fn solve_part1(input: &str) -> usize {
    0
}

pub fn solve_part2(input: &str) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    // #[test]
    // fn puzzle_example() {
    //     let input = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
    //     let costs: Vec<_> = input.lines().map(minimum_instructions).collect();
    //
    //     assert_eq!(costs, vec![3, 2, 5, 4, 1, 1]);
    //     assert_eq!(total_instructions(input), 16);
    // }
    //
    // #[test]
    // fn part2_example() {
    //     let input = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r";
    //     assert_eq!(solve_part2(input), 16);
    // }
}
