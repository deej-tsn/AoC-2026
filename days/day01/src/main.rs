//! Advent of Code 2026 — Day 01
//!
//! Drop the real puzzle input in `input.txt` next to this crate's `Cargo.toml`
//! (falls back to `example.txt` if `input.txt` is missing).
//!
//! Run it with:  cargo run -p day01

use std::fs;
use std::path::Path;

fn part1(input: &str) -> Option<u64> {
    let _ = input;
    println!("{:?}", input); 
    None
}

fn part2(input: &str) -> Option<u64> {
    let _ = input;
    // TODO
    None
}

fn main() {
    let input = load();
    println!("day 01 part 1: {:?}", part1(&input));
    println!("day 01 part 2: {:?}", part2(&input));
}

/// Reads `input.txt`, or `example.txt` when the real input is not there yet.
fn load() -> String {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let real = dir.join("input.txt");
    let example = dir.join("example.txt");
    let path = if real.is_file() { real } else { example };
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("could not read {}: {e}", path.display()))
}
