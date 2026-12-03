//! Day 3: count squares at any rotation with a tree at each corner.
//! https://adventofcode.com/2026/day/3

use std::error::Error;

// Each day's problem has three general steps:
// read(path) -> bytes
// parse(bytes) -> Data type
// solve(Data type) -> Answer type
type Data = Vec<Vec<bool>>;
type Answer = u128;

// Turn file bytes into rows of tree locations: true for a tree, false for ground.
fn parse(bytes: &[u8]) -> Result<Data, Box<dyn Error>> {
    let text = std::str::from_utf8(bytes)?;
    let mut data = Vec::new();
    for line in text.lines() {
        let mut row = Vec::new();
        for cell in line.chars() {
            match cell {
                '#' => row.push(true),
                '.' => row.push(false),
                _ => return Err(format!("Unexpected map character: {cell}").into()),
            }
        }
        data.push(row);
    }
    if let Some(first_row) = data.first()
        && data.iter().any(|row| row.len() != first_row.len())
    {
        return Err("Map rows must have the same width".into());
    }
    Ok(data)
}

fn part1(trees: &Data) -> Answer {
    let height = trees.len();
    let mut squares = 0;
    for (top, row) in trees.iter().enumerate() {
        for (left, &has_tree) in row.iter().enumerate() {
            if !has_tree {
                continue;
            }
            // Each square has one top-left corner; only try sizes that fit the map.
            let largest_side = (height - top - 1).min(row.len() - left - 1);
            for side in 1..=largest_side {
                let bottom = top + side;
                let right = left + side;
                // The inside and edges can contain anything: only corners matter.
                if trees[top][right] && trees[bottom][left] && trees[bottom][right] {
                    squares += 1;
                }
            }
        }
    }
    squares
}

fn part2(trees: &Data) -> Answer {
    let mut tree_positions = Vec::new();
    for (row, cells) in trees.iter().enumerate() {
        for (column, &has_tree) in cells.iter().enumerate() {
            if has_tree {
                tree_positions.push((row, column));
            }
        }
    }

    let mut squares = 0;
    for &(top_row, top_column) in &tree_positions {
        for &(right_row, right_column) in &tree_positions {
            // Start at the topmost corner (top-left for a horizontal top edge).
            // Its clockwise neighbor must be to the right, and no higher.
            if right_column <= top_column || right_row < top_row {
                continue;
            }
            let across = right_column - top_column;
            let down = right_row - top_row;

            // A quarter-turn changes "across right, down" to "down left, across down".
            // Apply that move to both ends of the first side to get the other corners.
            if down > top_column || right_row + across >= trees.len() {
                continue; // The square would extend beyond the map.
            }
            let left_row = top_row + across;
            let left_column = top_column - down;
            let bottom_row = right_row + across;
            let bottom_column = right_column - down;
            if trees[left_row][left_column] && trees[bottom_row][bottom_column] {
                squares += 1;
            }
        }
    }
    squares
}

fn main() -> Result<(), Box<dyn Error>> {
    aoc_2026::run("data/day03.txt", parse, part1, part2)
}
