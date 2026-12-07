use std::env;

fn main() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let (year, day, part, file) = match args.as_slice() {
        [year, day, part] => (year, day, part, None),
        [year, day, part, file] => (year, day, part, Some(file.as_str())),
        _ => return Err("Usage: aoc <year> <day> <part> [filename]".to_string()),
    };

    let year = year.parse::<u16>().map_err(|_| "Year must be a number")?;
    let day = day
        .parse::<u8>()
        .ok()
        .filter(|day| (1..=25).contains(day))
        .ok_or("Day must be 1–25")?;
    let part = part
        .parse::<u8>()
        .ok()
        .filter(|part| (1..=2).contains(part))
        .ok_or("Part must be 1 or 2")?;
    let default_file = format!("{day:02}.txt");
    let file = file.unwrap_or(&default_file);

    eprintln!("Running part {part} of day {day} of year {year} with file {file}");
    aoc::solve(year, day, part, file);

    Ok(())
}
