//! Advent of Code 2026 — Day 03
//!
//! Drop the real puzzle input in `input.txt` next to this crate's `Cargo.toml`
//! (falls back to `example.txt` if `input.txt` is missing).
//!
//! Run it with:  cargo run -p day03

use std::collections::HashMap;
use std::fs;
use std::path::Path;

struct Grid {
    grid_values: Vec<Vec<bool>>,
    row_totals: Vec<i32>,
    column_totals: Vec<i32>
}

impl Grid {
    fn new(input: &str) -> Self {
        let mut dict: HashMap<char, bool> = HashMap::new();
        dict.insert('.', false);
        dict.insert('#', true);
        let grid_values = input.lines()
            .map(|row| row.chars().map(|c| dict[&c]).collect::<Vec<bool>>())
            .collect::<Vec<Vec<bool>>>();
        let row_totals = grid_values.iter().map(|row| row.iter().map(|&v| v as i32).sum()).collect::<Vec<i32>>();
        let mut col_totals:Vec<i32> = vec![0; grid_values[0].len()];
        for index in 0..grid_values.len() {
            for col in 0..grid_values[0].len() {
                col_totals[col] += grid_values[index][col] as i32
            }
        }

        Grid { grid_values, row_totals, column_totals:col_totals}
    }

    fn remove_useless_rows_columns(self) -> Grid{
        let rows_to_remove : Vec<usize> = self.row_totals
            .iter()
            .enumerate()
            .filter(|(_,num_in_row)| **num_in_row < 2)
            .map(|(i, _)| i)
            .collect();

        let columns_to_remove:Vec<usize> = self.column_totals   
            .iter()
            .enumerate()
            .filter(|(_,num_in_row)| **num_in_row < 2)
            .map(|(i, _)| i)
            .collect();

        println!("{:?}",rows_to_remove);
        println!("{:?}",columns_to_remove);

        
        self
    }

}


fn part1(input: &str) -> Option<u64> {
    let grid = Grid::new(input);
    for row in &grid.grid_values{
            println!("{:?}", row);
    }
    grid.remove_useless_rows_columns();
    None
}

fn part2(input: &str) -> Option<u64> {
    let _ = input;
    // TODO
    None
}

fn main() {
    let input = load();
    println!("day 03 part 1: {:?}", part1(&input));
    println!("day 03 part 2: {:?}", part2(&input));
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
