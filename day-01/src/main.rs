// Advent of Code 2026 Day 1
// https://adventofcode.com/2026/day/1
// Usage: `cargo run <input-file>

use std::collections::HashMap;
use std::{env, fs};

fn main() {
    let input_filename = env::args().nth(1).expect("please supply an input filename");
    let input = fs::read_to_string(input_filename).expect("failed to read input");

    let mut frequencies_map: HashMap<&str, usize> = HashMap::new();

    for id in input.trim().split('\n') {
        *frequencies_map.entry(id).or_insert(0) += 1;
    }

    let mut frequencies_vec: Vec<(&str, usize)> = frequencies_map.into_iter().collect();

    frequencies_vec.sort_unstable_by_key(|(_id, count)| -1 * (*count) as isize);

    let part_one: usize = frequencies_vec
        .iter()
        .take(3)
        .map(|(id, _count)| id.parse::<usize>().unwrap())
        .product();

    let part_two: usize = frequencies_vec
        .iter()
        .rev()
        .take(3)
        .map(|(id, _count)| id.parse::<usize>().unwrap())
        .product();

    println!("The answer to part one is: {part_one}");
    println!("The answer to part two is: {part_two}");
}
