//! Advent of Code 2026 — Day 01
//!
//! Drop the real puzzle input in `input.txt` next to this crate's `Cargo.toml`
//! (falls back to `example.txt` if `input.txt` is missing).
//!
//! Run it with:  cargo run -p day01

use std::fs;
use std::path::Path;
use std::collections::HashMap;

// Note: I run the same sorting function over the same input for both parts, 
// but I could have just as easily saved the sorted lists and passed them to each part. 
// I just wanted to keep each part self-contained for ease of development/practice.

// Time complexity: O(n log n) for sorting, O(n) for counting, so overall O(n log n)
//      - could stop sorting early if we only need the top 3 and bottom 3 for O(n) 
//        but not worth extra complexity for initial rust practice
// Space complexity: O(n) for storing the counts in a hashmap and then a vector of counts

fn convert_input_to_sorted_list_by_appearences(input: &str) -> Vec<(u32, u32)> {
    // convert from str to list of numbers
    let list_of_numbers = input.split('\n').map(|c| c.parse::<u32>().unwrap()).collect::<Vec<_>>();

    // populate hashmap with list of numbers
    // (number, # of appearances of number)
    let mut counts:HashMap<u32, u32> = HashMap::new();
    for ele in list_of_numbers {
        *counts.entry(ele).or_insert(0) += 1;
    }

    // turn hashmap into list and sort
    let mut count_vec = counts.into_iter().collect::<Vec<_>>();
    count_vec.sort_by(|a,b| b.1.cmp(&a.1));
    return count_vec;
}   

fn part1(input: &str) -> Option<u64> {
    // convert from str to list of numbers
    let count_vec = convert_input_to_sorted_list_by_appearences(input);
    // take first 3 elements of sorted list and multiple together
    let result = count_vec
        .into_iter()
        .take(3)
        .map(|(value, _)| value as u64)
        .product::<u64>();
    Some(result)
}

fn part2(input: &str) -> Option<u64> {
    let count_vec = convert_input_to_sorted_list_by_appearences(input);
    // take last 3 elements of sorted list and multiple together 
    let result = count_vec.into_iter().rev().take(3).map(|(value,_)| value as u64).product::<u64>();
    Some(result)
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
