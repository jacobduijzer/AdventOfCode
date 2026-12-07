pub(super) fn solve(part: u8, input: &str) -> Option<String> {
    match part {
        1 => Some(solve_part1(input).to_string()),
        2 => Some(solve_part2(input).to_string()),
        _ => None,
    }
}

pub fn solve_part1(input: &str) -> usize {
   total_instructions(input)
}

pub fn solve_part2(input: &str) -> usize {
    let barcode = input.lines().collect::<String>();
    minimum_instructions(&barcode)
}

pub fn total_instructions(input: &str) -> usize {
    input.lines().map(minimum_instructions).sum()
}

fn minimum_instructions(barcode: &str) -> usize {
    let bytes = barcode.as_bytes();
    assert!(!bytes.is_empty(), "barcodes must not be empty");

    'periods: for period in 1..=bytes.len() {
        let mut slots = vec![None; period];

        for (i, &color) in bytes.iter().enumerate() {
            if color == b'?' {
                continue;
            }

            let slot = &mut slots[i % period];
            match *slot {
                Some(previous) if previous != color => continue 'periods,
                Some(_) => {}
                None => *slot = Some(color),
            }
        }

        return period;
    }

    unreachable!("the full barcode length is always a valid period")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puzzle_example() {
        let input = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
        let costs: Vec<_> = input.lines().map(minimum_instructions).collect();

        assert_eq!(costs, vec![3, 2, 5, 4, 1, 1]);
        assert_eq!(total_instructions(input), 16);
    }

    #[test]
    fn part2_example() {
        let input = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r";
        assert_eq!(solve_part2(input), 16);
    }
}
