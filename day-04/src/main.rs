// Advent of Code 2026 Day 4
// https://adventofcode.com/2026/day/4
// Usage: `cargo run <input-file>

use std::collections::{BinaryHeap, HashSet};
use std::{env, fs};

fn main() {
    let input_filename = env::args().nth(1).expect("please supply an input filename");
    let input = fs::read_to_string(input_filename).expect("failed to read input");

    let barcodes: Vec<Vec<u8>> = input
        .trim()
        .split('\n')
        .map(|barcode| barcode.bytes().collect())
        .collect();

    let part_one: usize = barcodes
        .iter()
        .map(|barcode| min_instructions(&barcode))
        .sum();

    println!("The answer to part one is {part_one}");
}

const WILD: u8 = b'?';

#[derive(Clone, PartialEq, Eq)]
struct Instructions(Vec<u8>);

impl Ord for Instructions {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other
            .0
            .len()
            .cmp(&self.0.len())
            .then_with(|| other.0.cmp(&self.0))
    }
}

impl PartialOrd for Instructions {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(&other))
    }
}

#[derive(PartialEq, Eq, Debug)]
enum PrintResult {
    Success,
    Fail(usize),
}

use PrintResult::{Fail, Success};

fn unique_colors(barcode: &[u8]) -> HashSet<u8> {
    let mut unique: HashSet<u8> = HashSet::new();

    barcode
        .iter()
        .cloned()
        .filter(|c| *c != WILD)
        .for_each(|c| {
            unique.insert(c);
        });

    unique
}

fn min_instructions(barcode: &[u8]) -> usize {
    let unique = unique_colors(&barcode);
    if unique.len() < 2 {
        return 1;
    }

    let mut best_solution_len = barcode.len();

    let mut candidates: BinaryHeap<Instructions> = BinaryHeap::new();
    candidates.push(Instructions(vec![]));

    while let Some(Instructions(candidate)) = candidates.pop() {
        if candidate.len() > best_solution_len {
            break;
        }
        if try_print(&barcode, &candidate) == Success {
            if candidate.len() < best_solution_len {
                best_solution_len = candidate.len();
            }
        } else {
            match barcode[candidate.len()] {
                WILD => {
                    for color in unique.iter() {
                        let mut new_instructions = candidate.clone();
                        new_instructions.push(*color);
                        candidates.push(Instructions(new_instructions));
                    }
                }
                color => {
                    let mut new_instructions = candidate.clone();
                    new_instructions.push(color);
                    candidates.push(Instructions(new_instructions));
                }
            }
        }
    }

    best_solution_len
}

fn try_print(barcode: &[u8], instructions: &[u8]) -> PrintResult {
    if instructions.len() == 0 {
        return Fail(0);
    }
    for (position, (bc, ic)) in barcode.iter().zip(instructions.iter().cycle()).enumerate() {
        if bc != ic && *bc != WILD {
            return Fail(position);
        }
    }
    Success
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_unique_colors() {
        assert_eq!(
            unique_colors(b"rgbrgbrgbr"),
            HashSet::from([b'r', b'g', b'b'])
        );

        assert_eq!(unique_colors(b"?rv"), HashSet::from([b'r', b'v']));
        assert_eq!(
            unique_colors(b"o??v???y"),
            HashSet::from([b'o', b'v', b'y'])
        );
        assert_eq!(unique_colors(b"???"), HashSet::from([]));
    }

    #[test]
    fn test_min_instructions() {
        assert_eq!(min_instructions(b"???"), 1);
        assert_eq!(min_instructions(b"??b?????"), 1);
        assert_eq!(min_instructions(b"rgbrgbrgbr"), 3);
        assert_eq!(min_instructions(b"?rv"), 2);
    }

    #[test]
    fn test_test_print() {
        assert_eq!(try_print(b"rgbrgbrgbr", b"r"), Fail(1));
        assert_eq!(try_print(b"rgbrgbrgbr", b"rgb"), Success);
        assert_eq!(try_print(b"?rv", b"vr"), Success);
        assert_eq!(try_print(b"??b?????", b"b"), Success);
        assert_eq!(try_print(b"???", b"o"), Success);
    }
}
