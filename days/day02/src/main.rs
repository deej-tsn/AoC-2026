//! Advent of Code 2026 — Day 02
//!
//! Drop the real puzzle input in `input.txt` next to this crate's `Cargo.toml`
//! (falls back to `example.txt` if `input.txt` is missing).
//!
//! Run it with:  cargo run -p day02

use std::cmp::max;
use std::collections::HashMap;
use std::fs;
use std::path::Path;



fn part1(input: &str, value_matrix: &Vec<Vec<i32>>, dict: HashMap<&str, i32>) -> Option<i32> {
    let mut distance:i32 = 0;
    let mut pointer: i32 = 0;
    let instruction = input.chars().map(|c| dict[c.to_string().as_str()]).collect::<Vec<i32>>();
    for i in instruction{
        distance += value_matrix[pointer as usize][i as usize];
        pointer = i;
    }
    Some(distance)
}

fn part2(input: &str, value_matrix: &Vec<Vec<i32>>, dict: HashMap<&str, i32>) -> Option<u64> {
    let mut dict_of_instruction_appearences: HashMap<char, i32> = HashMap::new();
    let mut distance:u64 = 0;

    for i in input.chars(){
        *dict_of_instruction_appearences.entry(i).or_insert(0) += 1;
    }

    println!("dict_of_instruction_appearences: {:?}", dict_of_instruction_appearences);
    let mut currentPointer: Option<char> = Some('r');
    while currentPointer.is_some(){
        
        distance += (dict_of_instruction_appearences.remove(&currentPointer.unwrap()).unwrap_or(0) * 6) as u64;
        println!("currentPointer: {:?}, distance: {:?}", currentPointer, distance);
        let value_matrix_current= &value_matrix[dict[currentPointer.unwrap().to_string().as_str()] as usize];
        // get instruction furtherest from currentPointer value
        let next_instruction_and_value = dict_of_instruction_appearences.keys().map(|c| (c, value_matrix_current[dict[c.to_string().as_str()] as usize])).max_by_key(|(_, v)| *v).unwrap_or((&'x', 0));
        let next_instruction = next_instruction_and_value.0.clone();
        let distance_to_next_instruction = next_instruction_and_value.1;
        if next_instruction == 'x'{
            break;
        }
        *dict_of_instruction_appearences.entry(next_instruction).or_default() -= 1;
        distance += distance_to_next_instruction as u64;
        currentPointer = Some(next_instruction);
    } 

    Some(distance)
}

fn main() {

    let value_matrix = vec![vec![6,1,2,3,4,5], vec![5,6,1,2,3,4], vec![4,5,6,1,2,3], vec![3,4,5,6,1,2], vec![2,3,4,5,6,1], vec![1,2,3,4,5,6]];
    let mut dict=HashMap::new();
    for (i,v) in vec!["r", "o", "y", "g", "b", "v"].into_iter().enumerate() {
        dict.insert(v, i.try_into().unwrap());
    }
    let input = load();
    println!("day 02 part 1: {:?}", part1(&input, &value_matrix, dict.clone()));
    println!("day 02 part 2: {:?}", part2(&input, &value_matrix, dict));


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
