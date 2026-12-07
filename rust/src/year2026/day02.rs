pub(super) fn solve(part: u8, input: &str) -> Option<String> {
    match part {
        1 => Some(solve_part1(input).to_string()),
        2 => Some(solve_part2(input).to_string()),
        _ => None,
    }
}

pub fn solve_part1(input: &str) -> u64 {
    let mut current = 0;
    let mut total = 0;

    for color in input.trim().chars() {
        let next = match color {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Unknown color: {color}"),
        };

        total += (next + 5 - current) % 6 + 1;
        current = next;
    }

    total
}

pub fn solve_part2(input: &str) -> usize {
    let mut counts = [0usize; 6];

    for color in input.trim().chars() {
        let index = match color {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Invalid color: {color}"),
        };
        counts[index] += 1;
    }

    let mut current = 0;
    let mut total = 0;

    loop {
        let next = (1..=6).rev().find_map(|distance| {
            let target = (current + distance) % 6;

            if counts[target] > 0 {
                Some((target, distance))
            } else {
                None
            }
        });

        match next {
            Some((target, distance)) => {
                counts[target] -= 1;
                current = target;
                total += distance;
            }
            None => break,
        }
    }

    total
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1_small_example_1() {
        assert_eq!(solve_part1("roygbv"), 11);
    }

    #[test]
    fn part_1_small_example_2() {
        assert_eq!(solve_part1("vbgyor"), 30);
    }

    #[test]
    fn part_1_small_example_3() {
        assert_eq!(solve_part1("vvvvvv"), 35);
    }

    #[test]
    fn part_1_small_example_4() {
        assert_eq!(solve_part1("obbvb"), 16);
    }

    #[test]
    fn test_first_number_part2() {
        assert_eq!(solve_part2("rybryb"), 32);
        assert_eq!(solve_part2("vrvbvg"), 33);
        assert_eq!(solve_part2("groovyyoyo"), 55);
        assert_eq!(solve_part2("roygbvroygbvroygbv"), 103);    }

}
