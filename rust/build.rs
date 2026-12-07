use std::env;
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::PathBuf;

fn main() -> io::Result<()> {
    let year_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("src/year2026");
    println!("cargo:rerun-if-changed={}", year_dir.display());

    let mut days = Vec::new();
    for entry in fs::read_dir(&year_dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(day) = name
            .to_str()
            .and_then(|name| name.strip_prefix("day")?.strip_suffix(".rs"))
            .and_then(|digits| digits.parse::<u8>().ok())
        else {
            continue;
        };
        if (1..=25).contains(&day)
            && name == format!("day{day:02}.rs").as_str()
            && entry.file_type()?.is_file()
        {
            days.push(day);
        }
    }
    days.sort_unstable();

    let mut code = String::new();
    for &day in &days {
        let module = format!("day{day:02}");
        let path = year_dir.join(format!("{module}.rs"));
        // The generated file lives in OUT_DIR, so module paths must be absolute.
        writeln!(code, "#[path = {path:?}]\nmod {module};").unwrap();
    }

    code.push_str("pub(super) fn solve(day: u8, part: u8, input: &str) -> Option<String> {\n");
    code.push_str("    match day {\n");
    for day in days {
        writeln!(code, "        {day} => day{day:02}::solve(part, input),").unwrap();
    }
    code.push_str("        _ => None,\n    }\n}\n");

    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("year2026.rs"), code)
}
