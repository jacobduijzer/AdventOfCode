use num::{BigRational, ToPrimitive, Zero};
use std::collections::{BTreeMap, HashMap};

pub(super) fn solve(part: u8, input: &str) -> Option<String> {
    match part {
        1 => solve_part1(input).map(|(x, y)| format!("{x},{y}")),
        2 => solve_part2(input).map(|(x, y)| format!("{x},{y}")),
        _ => None,
    }
}

pub fn solve_part1(input: &str) -> Option<(i64, i64)> {
    let rules = parse_input(input).unwrap();
    resolve("SHOVEL", &rules)
}

pub fn solve_part2(input: &str) -> Option<(i64, i64)> {
    let rules: Vec<_> = input.trim().lines().map(parse_line).collect::<Option<_>>()?;
    let mut pivots = BTreeMap::<_, (BTreeMap<_, BigRational>, [BigRational; 2])>::new();

    for (name, rule) in &rules {
        let (terms, [x, y]) = match rule {
            Rule::At { x, y } => (vec![(name, 1)], [*x, *y]),
            Rule::Offset { dx, dy, from } => (vec![(name, 1), (from, -1)], [*dx, *dy]),
            Rule::Between { first, second } => {
                (vec![(name, 2), (first, -1), (second, -1)], [0, 0])
            }
        };
        let mut row = BTreeMap::<_, BigRational>::new();
        for (landmark, coefficient) in terms {
            *row.entry((landmark == "X", landmark.as_str())).or_default() +=
                BigRational::from_integer(coefficient.into());
        }
        row.retain(|_, coefficient| !coefficient.is_zero());
        let mut rhs = [x, y].map(|value| BigRational::from_integer(value.into()));

        loop {
            let Some((&pivot, coefficient)) = row.first_key_value() else {
                if rhs.iter().any(|value| !value.is_zero()) {
                    return None;
                }
                break;
            };
            let coefficient = coefficient.clone();
            if let Some((known_row, known_rhs)) = pivots.get(&pivot) {
                for (&landmark, value) in known_row {
                    let entry = row.entry(landmark).or_default();
                    *entry -= &coefficient * value;
                    if entry.is_zero() {
                        row.remove(&landmark);
                    }
                }
                for (value, known) in rhs.iter_mut().zip(known_rhs) {
                    *value -= &coefficient * known;
                }
            } else {
                for value in row.values_mut().chain(rhs.iter_mut()) {
                    *value /= &coefficient;
                }
                pivots.insert(pivot, (row, rhs));
                break;
            }
        }
    }

    let (_, [x, y]) = pivots.get(&(true, "X"))?;
    if !x.is_integer() || !y.is_integer() {
        return None;
    }
    Some((x.to_integer().to_i64()?, y.to_integer().to_i64()?))
}

fn resolve(name: &str, rules: &HashMap<String, Rule>) -> Option<(i64, i64)> {
    match rules.get(name)? {
        Rule::At { x, y } => Some((*x, *y)),
        Rule::Offset { dx, dy, from } => {
            let (x, y) = resolve(from, rules)?;
            Some((x + *dx, y + *dy))
        }
        Rule::Between { first, second } => {
            let (x1, y1) = resolve(first, rules)?;
            let (x2, y2) = resolve(second, rules)?;
            Some(((x1 + x2) / 2, (y1 + y2) / 2))
        }
    }
}

#[derive(Debug)]
enum Rule {
    At { x: i64, y: i64 },
    Offset { dx: i64, dy: i64, from: String },
    Between { first: String, second: String },
}

fn parse_pair(text: &str) -> Option<(i64, i64)> {
    let (x, y) = text.split_once(',')?;
    Some((x.parse().ok()?, y.parse().ok()?))
}

fn parse_line(line: &str) -> Option<(String, Rule)> {
    let (name, instruction) = line.split_once(" is ")?;

    let rule = if let Some(coords) = instruction.strip_prefix("at ") {
        let (x, y) = parse_pair(coords)?;
        Rule::At { x, y }
    } else if let Some(names) = instruction.strip_prefix("between ") {
        let (first, second) = names.split_once(" and ")?;
        Rule::Between {
            first: first.to_owned(),
            second: second.to_owned(),
        }
    } else {
        let (offset, from) = instruction.split_once(" from ")?;
        let (dx, dy) = parse_pair(offset)?;
        Rule::Offset { dx, dy, from: from.to_owned() }
    };

    Some((name.to_owned(), rule))
}

fn parse_input(input: &str) -> Option<HashMap<String, Rule>> {
    input.trim().lines().map(parse_line).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_DATA_1: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn test_part_1_parse_test_data() {
        let parsed = parse_input(TEST_DATA_1).expect("sample input should parse");
        assert_eq!(parsed.iter().len(), 8);
        assert!(matches!(parsed.get("A"), Some(Rule::At { x: 10606, y: 13707 })));
        assert!(matches!(parsed.get("B"), Some(Rule::Offset { dx: 17, dy: -161, from }) if from == "A"));
        assert!(matches!(parsed.get("C"), Some(Rule::Offset { dx: -91, dy: 60, from }) if from == "D"));
        assert!(matches!(parsed.get("E"), Some(Rule::At { x: 10379, y: 13888})));
        assert!(matches!(parsed.get("E"), Some(Rule::At { x: 10379, y: 13888})));
        assert!(matches!(parsed.get("G"), Some(Rule::Offset { dx: 0, dy: 0, from }) if from == "H"));
        assert!(matches!(parsed.get("SHOVEL"), Some(Rule::Between { first, second }) if first == "F" && second == "C"));
        assert!(matches!(parsed.get("F"), Some(Rule::At { x: 9960, y: 13817})));
        assert!(matches!(parsed.get("D"), Some(Rule::Between { first, second }) if first == "E" && second == "B"));
    }

    #[test]
    fn test_part_1_test_data_1() {
        assert_eq!(solve_part1(TEST_DATA_1), Some((10185,13797)));
    }

    #[test]
    fn test_part_2_solves_midpoint_backwards() {
        let input = "PHP is between X and A\nA is at 10,20\nPHP is +3,-4 from A";
        assert_eq!(solve_part2(input), Some((16, 12)));
        assert_eq!(solve_part2("PHP is between X and A\nA is at 10,20"), None);
    }

    #[test]
    fn test_part_2_puzzle_input() {
        assert_eq!(
            solve(2, include_str!("input/07.txt")).as_deref(),
            Some("14327,13754")
        );
    }
}
