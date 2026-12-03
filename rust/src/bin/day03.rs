//! Day 3: count squares at any rotation with a tree at each corner.
//! https://adventofcode.com/2026/day/3

use aoc_2026::grid::{Cell, Grid, Vector};
use std::error::Error;

// Each day's problem has three general steps:
// read(path) -> bytes
// parse(bytes) -> Data type
// solve(Data type) -> Answer type
type Data = Grid<bool>;
type Answer = u128;

struct SquareSnapshot<'a> {
    // Keep the corners available for inspection, even though solving only counts matches.
    #[allow(dead_code)]
    cells: [&'a Cell<bool>; 4],
}

/// Return four tree corners clockwise from a cell in this grid, or None.
fn find_tree_square<'a>(
    grid: &'a Data,
    start: &'a Cell<bool>,
    side: Vector,
) -> Option<SquareSnapshot<'a>> {
    if side.dx == 0 && side.dy == 0 {
        return None; // A zero-length side is not a square.
    }
    if !start.value {
        return None;
    }
    let second = grid.offset(start.point, side)?;
    if !second.value {
        return None;
    }
    let turned_side = side.rotate(90).ok()?;
    let third = grid.offset(second.point, turned_side)?;
    if !third.value {
        return None;
    }
    let fourth = grid.offset(start.point, turned_side)?;
    if !fourth.value {
        return None;
    }
    Some(SquareSnapshot {
        cells: [start, second, third, fourth],
    })
}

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
    Ok(Grid::new(data)?)
}

fn part1(grid: &Data) -> Answer {
    let trees: Vec<_> = grid.iter().filter(|cell| cell.value).collect();
    let mut squares = 0;
    for (index, start) in trees.iter().enumerate() {
        for neighbor in &trees[index + 1..] {
            // Later trees on this row are to the right; stop when the row ends.
            if neighbor.point.y != start.point.y {
                break;
            }
            let side = Vector::between(start.point, neighbor.point);
            if find_tree_square(grid, start, side).is_some() {
                squares += 1;
            }
        }
    }
    squares
}

fn part2(grid: &Data) -> Answer {
    let trees: Vec<_> = grid.iter().filter(|cell| cell.value).collect();
    let mut squares = 0;
    for (index, start) in trees.iter().enumerate() {
        for neighbor in &trees[index + 1..] {
            // Later trees are on this row or below. Only keep those to the right.
            // Building clockwise from these sides counts each square once.
            if neighbor.point.x <= start.point.x {
                continue;
            }
            let side = Vector::between(start.point, neighbor.point);
            if find_tree_square(grid, start, side).is_some() {
                squares += 1;
            }
        }
    }
    squares
}

fn main() -> Result<(), Box<dyn Error>> {
    aoc_2026::run("data/day03.txt", parse, part1, part2)
}
