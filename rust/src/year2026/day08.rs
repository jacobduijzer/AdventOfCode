pub(super) fn solve(part: u8, input: &str) -> Option<String> {
    match part {
        1 => Some(solve_part1(input)),
        2 => Some(solve_part2(input).to_owned()),
        _ => None,
    }
}

pub fn solve_part1(input: &str) -> String {
    solve_password(input, 0)
}

pub fn solve_part2(input: &str) -> String {
    solve_password(input, 100_000_000_000_000)
}

struct PasswordConfig {
    seed: String,
    password_start: usize,
    password_length: usize,
}

fn parse_config(input: &str) -> PasswordConfig {
    let mut lines = input.lines();

    PasswordConfig {
        seed: lines
            .next()
            .unwrap()
            .strip_prefix("Seed: ")
            .unwrap()
            .to_owned(),
        password_start: lines
            .next()
            .unwrap()
            .strip_prefix("Password start: ")
            .unwrap()
            .parse()
            .unwrap(),
        password_length: lines
            .next()
            .unwrap()
            .strip_prefix("Password length: ")
            .unwrap()
            .parse()
            .unwrap(),
    }
}

fn solve_password(input: &str, extra_start: u128) -> String {
    let config = parse_config(input);
    let seed = config.seed.as_bytes();

    let start = config.password_start as u128 + extra_start - 1;
    let end = start + config.password_length as u128;

    (start..end)
        .map(|pos| char::from(byte_at(seed, pos)))
        .collect()
}


fn byte_at(seed: &[u8], mut pos: u128) -> u8 {
    let seed_len = seed.len() as u128;

    while pos >= seed_len {
        let n = pos - seed_len;
        let step = (1 + (8 * n + 1).isqrt()) / 2;
        let block_start = step * (step - 1) / 2;
        let offset = n - block_start;

        pos = 2 * step - 2 - offset;
    }

    seed[pos as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_DATA_1: &str = "Seed: abcde
Password start: 60
Password length: 8";

    const TEST_DATA_2: &str = "Seed: hrcqnwdf
Password start: 1454
Password length: 16";

    #[test]
    fn test_part_1_parse_test_data_1() {
        let parsed = parse_config(TEST_DATA_1);
        assert_eq!(parsed.seed, "abcde");
        assert_eq!(parsed.password_start, 60);
        assert_eq!(parsed.password_length, 8);
    }

    #[test]
    fn test_part_1_parse_test_data_2() {
        let parsed = parse_config(TEST_DATA_2);
        assert_eq!(parsed.seed, "hrcqnwdf");
        assert_eq!(parsed.password_start, 1454);
        assert_eq!(parsed.password_length, 16);
    }

    #[test]
    fn test_part_1_with_test_data() {
        assert_eq!(solve_part1(TEST_DATA_1), "dceacbed")
    }

    #[test]
    fn test_part_2_with_test_data() {
        assert_eq!(solve_part2(TEST_DATA_1), "edebcaac")
    }
}
