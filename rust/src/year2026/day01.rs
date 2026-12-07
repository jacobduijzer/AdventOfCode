use std::collections::HashMap;

pub(super) fn solve(part: u8, input: &str) -> Option<String> {
    match part {
        1 => Some(solve_part1(input).to_string()),
        2 => Some(solve_part2(input).to_string()),
        _ => None,
    }
}

fn most_common(input: &str) -> Vec<(u64, usize)> {
    let mut counts = HashMap::new();

    for number in input.split_whitespace() {
        let number: u64 = number.parse().expect("Invalid number");
        *counts.entry(number).or_insert(0) += 1;
    }

    let mut counts: Vec<_> = counts.into_iter().collect();

    // Highest frequency first; smaller number first for ties.
    counts.sort_unstable_by(|a, b| {
        b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0))
    });
    counts
}

pub fn solve_part1(input: &str) -> u64 {
    let counts = most_common(input);

    counts.into_iter()
        .take(3) // counts must already be sorted by frequency
        .map(|(number, _)| u64::from(number))
        .product()
}

pub fn solve_part2(input: &str) -> u64 {
    let counts = most_common(input);
    counts.into_iter()
        .rev()
        .take(3)
        .map(|(number, _)| u64::from(number))
        .product()
}


#[cfg(test)]
mod tests {
    use super::*;

    const TEST_DATA_1: &str = "57
    57
    55
    57
    76
    78
    57
    45
    43
    78
    43
    76
    43
    78
    57
    45
    57
    76
    43
    43
    76";



    #[test]
    fn test_first_number_part1() {
        assert_eq!(solve_part1(TEST_DATA_1), 186276);
    }

    #[test]
    fn test_first_number_part2() {
        assert_eq!(solve_part2(TEST_DATA_1), 193050);
    }

}
