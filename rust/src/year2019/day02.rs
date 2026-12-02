fn fuel_requered_pt1(input: &i64) -> i64 {
    input / 3 - 2
}

fn fuel_required_pt2(mut mass: i64) -> i64 {
    let mut total = 0;

    loop {
        let fuel = fuel_requered_pt1(&mass);
        if fuel <= 0 {
            break;
        }

        total += fuel;
        mass = fuel;
    }

    total
}

pub fn solve_part1(input: &str) -> i64 {
    input.lines()
        .map(|line| fuel_requered_pt1(&line.parse::<i64>().unwrap()))
        .sum()
}

pub fn solve_part2(input: &str) -> i64 {
    input
        .lines()
        .map(|line| {
            let mass = line.trim().parse::<i64>().expect("Invalid mass");
            fuel_required_pt2(mass)
        })
        .sum()
}


#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("12", 2)]
    #[case("100765", 33586)]
    fn test_fuel_required_calc(
        #[case] input: &str,
        #[case] expected: i64
    ) {
        assert_eq!(fuel_requered_pt1(&input.parse::<i64>().unwrap()), expected);
    }
}
