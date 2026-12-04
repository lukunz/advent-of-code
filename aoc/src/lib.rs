use std::path::PathBuf;

const INPUTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../inputs");

pub fn input(year: u16, day: u8) -> String {
    let path = PathBuf::from(INPUTS).join(format!("{year}/day{day:02}.txt"));
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("could not read {}: {e}", path.display()))
}
