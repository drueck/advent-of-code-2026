// Advent of Code 2026 Day 2
// https://adventofcode.com/2026/day/2
// Usage: `cargo run <input-file>

use std::collections::HashMap;
use std::{env, fs};

fn main() {
    let input_filename = env::args().nth(1).expect("please supply an input filename");
    let input = fs::read_to_string(input_filename).expect("failed to read input");

    let instructions = parse_instructions(&input);
    let part_one = move_robot(&instructions);

    let max_instructions = build_max_instructions(&instructions);
    let part_two = move_robot(&max_instructions);

    println!("The answer for part one is: {part_one}");
    println!("The answer for part one is: {part_two}");
}

fn parse_instructions(input: &str) -> Vec<u8> {
    input
        .trim()
        .chars()
        .map(|c| match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!("invalid instruction found"),
        })
        .collect()
}

fn build_max_instructions(instructions: &[u8]) -> Vec<u8> {
    let mut max_instructions = Vec::new();
    let mut counts = get_instruction_counts(&instructions);
    let mut candidate = 0;

    while max_instructions.len() < instructions.len() {
        let candidate_count = counts.entry(candidate).or_insert(0);
        if *candidate_count > 0 {
            max_instructions.push(candidate);
            *candidate_count -= 1;
        } else if candidate > 0 {
            candidate -= 1;
        } else {
            candidate = 5;
        }
    }

    max_instructions
}

fn get_instruction_counts(instructions: &[u8]) -> HashMap<u8, usize> {
    let mut counts = HashMap::new();
    for inst in instructions {
        *counts.entry(*inst).or_insert(0) += 1
    }
    counts
}

fn move_robot(instructions: &[u8]) -> usize {
    instructions
        .windows(2)
        .fold(distance(0, instructions[0]) as usize, |acc, pair| {
            acc + distance(pair[0], pair[1]) as usize
        })
}

fn distance(start: u8, end: u8) -> u8 {
    if end > start {
        end - start
    } else {
        6 - start + end
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one() {
        assert_eq!(move_robot(&parse_instructions("obbvb")), 16);
        assert_eq!(move_robot(&parse_instructions("roygbv")), 11);
        assert_eq!(move_robot(&parse_instructions("vbgyor")), 30);
        assert_eq!(move_robot(&parse_instructions("vvvvvv")), 35);
    }

    #[test]
    fn part_two() {
        assert_eq!(
            move_robot(&build_max_instructions(&parse_instructions("rybryb"))),
            32
        );

        assert_eq!(
            move_robot(&build_max_instructions(&parse_instructions("vrvbvg"))),
            33
        );

        assert_eq!(
            move_robot(&build_max_instructions(&parse_instructions("groovyyoyo"))),
            55
        );

        assert_eq!(
            move_robot(&build_max_instructions(&parse_instructions(
                "roygbvroygbvroygbv"
            ))),
            103
        );
    }
}
