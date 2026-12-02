use std::fs;
use std::path::Path;

pub fn read_file(year: u16, day: u8, folder: &str) -> String {
    let cwd = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");

    let filepath = cwd
        .join(format!("year{}", year))
        .join(format!("{}", folder))
        .join(format!("{:02}.txt", day));
    println!("path: {}", filepath.to_str().unwrap());
    let f = fs::read_to_string(filepath);
    f.expect("could not open input file")
}

pub fn read_file_by_name(year: u16, name: &str, folder: &str) -> String {
    let cwd = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");

    let filepath = cwd
        .join(format!("year{}", year))
        .join(format!("{}", folder))
        .join(format!("{}", name));
    println!("path: {}", filepath.to_str().unwrap());
    let f = fs::read_to_string(filepath);
    f.expect("could not open input file")
}
