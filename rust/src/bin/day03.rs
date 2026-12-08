//! Day 3: find squares in a grid.
//! https://adventofcode.com/2026/day/3
//!
//! At heart this is a geometry problem on a set of points. Rather than testing
//! every group of four points, pick two as one side of a square and work out
//! where the other two corners would have to be (turn the side 90 degrees),
//! then check whether those positions hold trees. Turning a step (dx, dy) by
//! 90 degrees gives (-dy, dx), which is a rotation matrix written out by hand.
//! https://en.wikipedia.org/wiki/Rotation_matrix
//!
//! Cost: we look at pairs of trees, so twice as many trees means about four
//! times the work. Checking every group of four would grow far faster.

use aoc_2026::grid::{Cell, Grid, Vector};
use std::error::Error;

// Each day's problem has three general steps:
// read(path) -> text
// parse(text) -> Data type
// solve(Data type) -> Answer type
type Data = Grid<bool>;
type Answer = u128;

/// Is there a square of trees whose first side runs from `start` along `side`?
/// Build the remaining corners clockwise (turn the side 90 degrees), stopping
/// early if a corner is outside the grid or is not a # (tree).
fn forms_tree_square(grid: &Data, start: &Cell<bool>, side: Vector) -> bool {
    if side.dx == 0 && side.dy == 0 {
        return false; // A zero-length side is not a square.
    }
    if !start.value {
        return false;
    }
    let Some(second) = grid.offset(start.point, side) else {
        return false;
    };
    if !second.value {
        return false;
    }
    let Ok(turned_side) = side.rotate(90) else {
        return false;
    };
    let Some(third) = grid.offset(second.point, turned_side) else {
        return false;
    };
    if !third.value {
        return false;
    }
    let Some(fourth) = grid.offset(start.point, turned_side) else {
        return false;
    };
    fourth.value
}

// Turn file text into a grid: true for # (tree), false for . (ground).
fn parse(text: &str) -> Result<Data, Box<dyn Error>> {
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

// Count tree-corner squares with horizontal and vertical sides.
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
            if forms_tree_square(grid, start, side) {
                squares += 1;
            }
        }
    }
    squares
}

// Include tree-corner squares tilted at any angle.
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
            if forms_tree_square(grid, start, side) {
                squares += 1;
            }
        }
    }
    squares
}

fn main() -> Result<(), Box<dyn Error>> {
    aoc_2026::run("data/day03.txt", parse, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_sample() -> Result<(), Box<dyn Error>> {
        let input = "\
#####
#####
#####
#####
#####";
        let data = parse(input)?;
        let answer = part1(&data);
        assert_eq!(answer, 30);
        Ok(())
    }

    #[test]
    fn part1_additional_examples() -> Result<(), Box<dyn Error>> {
        let examples = [
            (
                "\
#...#
.....
.....
.....
#...#",
                1,
            ),
            (
                "\
.#..#
.....
.....
.#..#
.....",
                1,
            ),
            (
                "\
.....
.....
.##..
.##..
.....",
                1,
            ),
            (
                "\
#.###
.##.#
##.##
.#.#.
.##.#",
                1,
            ),
            (
                "\
#..#
.##.
.##.
#..#",
                2,
            ),
            (
                "\
#...#
.....
..#.#
.....
#.#.#",
                2,
            ),
            (
                "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
                2,
            ),
            (
                "\
.##..
.##.#
.....
#.##.
..##.",
                2,
            ),
            (
                "\
#.#.#
.....
#.#.#
.....
#.#.#",
                5,
            ),
        ];
        for (map, expected) in examples {
            let data = parse(map)?;
            let answer = part1(&data);
            assert_eq!(answer, expected, "map:\n{map}");
        }
        Ok(())
    }

    #[test]
    fn part2_sample() -> Result<(), Box<dyn Error>> {
        let input = "\
#######
#######
#######
#######
#######
#######
#######";
        let data = parse(input)?;
        let answer = part2(&data);
        assert_eq!(answer, 196);
        Ok(())
    }

    #[test]
    fn part2_additional_examples() -> Result<(), Box<dyn Error>> {
        let examples = [
            (
                "\
#...#
.....
.....
.....
#...#",
                1,
            ),
            (
                "\
#.###
.##.#
##.##
.#.#.
.##.#",
                5,
            ),
            (
                "\
.#...
....#
.....
#....
...#.",
                1,
            ),
            (
                "\
..#..
.....
#...#
.....
..#..",
                1,
            ),
            (
                "\
....#..
.......
#......
.......
......#
.......
..#....",
                1,
            ),
            (
                "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
                6,
            ),
            (
                "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
                6,
            ),
        ];
        for (map, expected) in examples {
            let data = parse(map)?;
            let answer = part2(&data);
            assert_eq!(answer, expected, "map:\n{map}");
        }
        Ok(())
    }
}
