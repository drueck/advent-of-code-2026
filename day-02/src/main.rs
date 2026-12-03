// Advent of Code 2026 Day 2
// https://adventofcode.com/2026/day/2
// Usage: `cargo run <input-file>

use std::{env, fs};

fn main() {
    let input_filename = env::args().nth(1).expect("please supply an input filename");
    let input = fs::read_to_string(input_filename).expect("failed to read input");

    let instructions = parse_instructions(&input);
    let part_one = move_robot(&instructions);

    println!("The answer for part one is: {part_one}")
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
}
