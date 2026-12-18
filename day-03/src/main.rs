// Advent of Code 2026 Day 3
// https://adventofcode.com/2026/day/3
// Usage: `cargo run <input-file>

use std::collections::HashSet;
use std::{cmp, env, fs};

const TREE: u8 = b'#';

fn main() {
    let input_filename = env::args().nth(1).expect("please supply an input filename");
    let input = fs::read_to_string(input_filename).expect("failed to read input");

    let grid = Forest::new(&input);

    let mut squares: HashSet<Square> = HashSet::new();
    let mut squares_including_rotations: HashSet<Square> = HashSet::new();

    for row in 0..(grid.rows as isize - 1) {
        for left in 0..(grid.cols as isize - 1) {
            if grid.get(row, left) == Some(TREE) {
                squares.extend(grid.get_tree_squares(row, left, false));
                squares_including_rotations.extend(grid.get_tree_squares(row, left, true));
            }
        }
    }

    println!("The answer to part one is {}", squares.len());
    println!(
        "The answer to part two is {}",
        squares_including_rotations.len()
    );
}

#[derive(PartialOrd, Ord, Eq, PartialEq, Hash)]
struct Point {
    row: isize,
    col: isize,
}

impl Point {
    fn new(row: isize, col: isize) -> Self {
        Self { row: row, col: col }
    }
}

#[derive(PartialEq, Eq, Hash)]
struct Square {
    points: [Point; 4],
}

impl Square {
    fn new(top: isize, left: isize, size: isize, rotation: isize) -> Self {
        let mut points: [Point; 4] = [
            Point::new(top, left),
            Point::new(top + rotation, left + size - rotation),
            Point::new(top + size - rotation, left - rotation),
            Point::new(top + size, left + size - (rotation * 2)),
        ];
        points.sort();
        Self { points: points }
    }
}

struct Forest {
    data: Vec<u8>,
    rows: usize,
    cols: usize,
}

impl Forest {
    fn new(input: &str) -> Self {
        let cols = input.as_bytes().iter().position(|c| *c == b'\n').unwrap();
        let data = input.replace("\n", "").into_bytes();
        let rows = data.len() / cols;
        Self { data, rows, cols }
    }

    fn get(&self, row: isize, col: isize) -> Option<u8> {
        if let Some(index) = self.coord_to_index(row, col) {
            Some(self.data[index])
        } else {
            None
        }
    }

    fn coord_to_index(&self, row: isize, col: isize) -> Option<usize> {
        if row < 0 || row > self.rows as isize - 1 || col < 0 || col > self.cols as isize - 1 {
            return None;
        }
        Some(row as usize * self.cols + col as usize)
    }

    // This cheats for efficiency by not checking the top left since it has already been checked by
    // main. It also duplicates the logic for creating the points from these inputs that Square also
    // implements in its new function, but we want to short circuit as soon as possible and not do
    // the work of constructing all four points and sorting them just to then do this check.
    fn is_tree_square(&self, top: isize, left: isize, size: isize, rotation: isize) -> bool {
        self.get(top + rotation, left + size - rotation) == Some(TREE)
            && self.get(top + size - rotation, left - rotation) == Some(TREE)
            && self.get(top + size, left + size - (rotation * 2)) == Some(TREE)
    }

    fn get_tree_squares(
        &self,
        top: isize,
        left: isize,
        include_rotations: bool,
    ) -> HashSet<Square> {
        let mut squares = HashSet::new();
        let max_col = cmp::min(self.cols as isize - 1, left + self.rows as isize - 1 - top);
        for right in (left + 1)..=max_col {
            let size = right - left;
            if self.is_tree_square(top, left, size, 0) {
                squares.insert(Square::new(top, left, size, 0));
            }
        }
        if include_rotations {
            for size in 1..(self.cols as isize) {
                for rotation in 1..=left {
                    if self.is_tree_square(top, left, size, rotation) {
                        squares.insert(Square::new(top, left, size, rotation));
                    }
                }
            }
        }
        squares
    }
}
