use std::collections::HashSet;

enum Button<'a> {
    Append(&'a str),
    Multiply(usize),
    Divide(usize),
    Replace(&'a str, &'a str),
    Octal,
    Backspace,
}

impl<'a> Button<'a> {
    fn parse(token: &'a str) -> Self {
        let label = token
            .strip_prefix('[')
            .and_then(|label| label.strip_suffix(']'))
            .expect("button labels must be enclosed in brackets");

        match label {
            "oct" => Self::Octal,
            "bksp" => Self::Backspace,
            _ => {
                if let Some(factor) = label.strip_prefix('*') {
                    Self::Multiply(factor.parse().expect("invalid multiplier"))
                } else if let Some(divisor) = label.strip_prefix('/') {
                    Self::Divide(divisor.parse().expect("invalid divisor"))
                } else if let Some((from, to)) = label.split_once("->") {
                    Self::Replace(from, to)
                } else {
                    Self::Append(label)
                }
            }
        }
    }

    fn apply(&self, value: usize) -> usize {
        match self {
            Self::Append(digits) => format!("{value}{digits}")
                .parse()
                .expect("invalid appended value"),
            Self::Multiply(factor) => value * factor,
            Self::Divide(divisor) => value / divisor,
            Self::Replace(from, to) => value
                .to_string()
                .replace(from, to)
                .parse()
                .expect("invalid replacement value"),
            Self::Octal => format!("{value:o}").parse().expect("invalid octal display"),
            Self::Backspace => value / 10,
        }
    }
}

pub(super) fn solve(part: u8, input: &str) -> Option<String> {
    match part {
        1 => Some(solve_part1(input).to_string()),
        2 => Some(solve_part2(input).to_string()),
        _ => None,
    }
}

pub fn solve_part1(input: &str) -> usize {
    let buttons: Vec<_> = input.split_whitespace().map(Button::parse).collect();
    let mut current = HashSet::from([0]);
    let mut seen = current.clone();

    for _ in 0..3 {
        let mut next = HashSet::new();
        for value in current {
            for button in &buttons {
                next.insert(button.apply(value));
            }
        }
        seen.extend(next.iter().copied());
        current = next;
    }

    seen.into_iter().sum()
}

pub fn solve_part2(input: &str) -> usize {
    const DISPLAY_LIMIT: usize = 10_000;

    let buttons: Vec<_> = input.split_whitespace().map(Button::parse).collect();
    let mut seen = [false; DISPLAY_LIMIT];
    let mut pending = vec![0];
    seen[0] = true;
    let mut sum = 0;

    while let Some(value) = pending.pop() {
        for button in &buttons {
            let next = button.apply(value);
            if next < DISPLAY_LIMIT && !seen[next] {
                seen[next] = true;
                pending.push(next);
                sum += next;
            }
        }
    }

    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puzzle_example() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(solve_part1(input), 4268);
        assert_eq!(solve_part2(input), 35_332_647);
    }

    #[test]
    fn counts_distinct_values_through_three_presses() {
        assert_eq!(solve_part1("[12]\n[12]"), 12 + 1212 + 121212);
        assert_eq!(solve_part1(""), 0);
    }

    #[test]
    fn part2_counts_four_digit_values_once() {
        assert_eq!(solve_part2("[9] [9] [bksp]"), 9 + 99 + 999 + 9999);
    }

    #[test]
    fn replacement_uses_display_digits() {
        assert_eq!(Button::parse("[0->8]").apply(0), 8);
        assert_eq!(Button::parse("[1->0]").apply(1012), 2);
    }
}
