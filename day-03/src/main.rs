// Advent of Code 2026 Day 3
// https://adventofcode.com/2026/day/3
// Usage: `cargo run <input-file>

use std::{cmp, env, fs};

const TREE: u8 = b'#';

fn main() {
    let input_filename = env::args().nth(1).expect("please supply an input filename");
    let input = fs::read_to_string(input_filename).expect("failed to read input");

    let grid = Grid::new(&input);

    let mut squares: usize = 0;

    for row in 0..(grid.rows - 1) {
        for left in 0..(grid.cols - 1) {
            if grid.get(row, left) == TREE {
                // stop when you get to the end of the row, or if you wouldn't be able to make a
                // square anymore because the size would be outside the grid
                let max_col = cmp::min(grid.cols - 1, left + grid.rows - 1 - row);
                for right in (left + 1)..=max_col {
                    let bottom = row + right - left;
                    if grid.get(row, right) == TREE
                        && grid.get(bottom, left) == TREE
                        && grid.get(bottom, right) == TREE
                    {
                        squares += 1;
                    }
                }
            }
        }
    }

    println!("The answer to part one is {}", squares);
}

struct Grid {
    data: Vec<u8>,
    rows: usize,
    cols: usize,
}

impl Grid {
    fn new(input: &str) -> Self {
        let cols = input.as_bytes().iter().position(|c| *c == b'\n').unwrap();
        let data = input.replace("\n", "").into_bytes();
        let rows = data.len() / cols;
        Self { data, rows, cols }
    }

    fn get(&self, row: usize, col: usize) -> u8 {
        let index = self
            .coord_to_index(row, col)
            .expect("invalid row, col combo");
        self.data[index]
    }

    fn coord_to_index(&self, row: usize, col: usize) -> Option<usize> {
        if row > self.rows - 1 || col > self.cols - 1 {
            return None;
        }
        Some(row * self.cols + col)
    }
}
