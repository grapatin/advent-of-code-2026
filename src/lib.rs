//! Helpers shared by every day. Use them from a day as `aoc::read_input(DAY)`.

use std::fs;
use std::path::PathBuf;

/// Reads `inputs/dayNN.txt` and returns its contents as a `String`.
///
/// The path is resolved relative to the project root, so this works no matter
/// which directory you run `cargo` from.
pub fn read_input(day: u8) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(format!("day{day:02}.txt"));

    match fs::read_to_string(&path) {
        Ok(contents) => contents,
        Err(err) => panic!(
            "could not read {}: {err}\nSave your puzzle input there, or run scripts/new-day.sh {day}",
            path.display()
        ),
    }
}
