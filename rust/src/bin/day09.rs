//! Day 9: deduce the damaged traces on a circuit board.
//! https://adventofcode.com/2026/day/9
//!
//! This is a constraint satisfaction problem, the same family as sudoku. Every
//! tile keeps a list of the shapes it could still be, like pencil marks, and a
//! rule says which neighbors go together: if one tile reaches toward another,
//! the other must reach back. Crossing a shape off one tile can rule out shapes
//! next door, so we keep following those knock-on effects until they stop. That
//! is called constraint propagation, and it is all part 1 needs.
//! https://en.wikipedia.org/wiki/Constraint_satisfaction_problem
//! https://en.wikipedia.org/wiki/Local_consistency
//!
//! Part 2 adds a rule that is not about neighbors: all the traces must form one
//! loop. We use it through proof by contradiction. Suppose a tile has some
//! shape and follow the consequences; if a tile runs out of shapes or a small
//! loop closes, the tile cannot have that shape. This is not guaranteed to
//! finish every possible board, but it finishes the puzzle's.
//! https://en.wikipedia.org/wiki/Proof_by_contradiction
//!
//! Cost: a tile is only looked at again when a neighbor loses a shape, and
//! there are only six shapes to lose, so part 1 grows in step with the board.
//! Part 2 runs one trial per shape still in doubt. Most trials disturb only a
//! few nearby tiles, though checking for a closed loop can mean walking a long
//! way along a trace.

use aoc_2026::grid::{Grid, Point, Vector};
use std::error::Error;

// Each day's problem has three general steps:
// read(path) -> text
// parse(text) -> Data type
// solve(Data type) -> Answer type
type Data = Grid<Possible>;
// A total print time in microseconds.
type Answer = u64;

// The six shapes a trace can have. Each connects in exactly two directions.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Shape {
    Vertical,   // |
    Horizontal, // -
    CornerF,    // F: down and right
    Corner7,    // 7: down and left
    CornerL,    // L: up and right
    CornerJ,    // J: up and left
}

const ALL_SHAPES: [Shape; 6] = [
    Shape::Vertical,
    Shape::Horizontal,
    Shape::CornerF,
    Shape::Corner7,
    Shape::CornerL,
    Shape::CornerJ,
];

// The shapes one tile could still be, like pencil marks in a sudoku square.
// An obstruction has none, an intact trace has one, and a damaged trace
// starts with all six.
type Possible = Vec<Shape>;

// One step in each direction. y grows downward, so up is -1.
const UP: Vector = Vector { dx: 0, dy: -1 };
const DOWN: Vector = Vector { dx: 0, dy: 1 };
const LEFT: Vector = Vector { dx: -1, dy: 0 };
const RIGHT: Vector = Vector { dx: 1, dy: 0 };
const DIRECTIONS: [Vector; 4] = [UP, DOWN, LEFT, RIGHT];

/// The two directions a shape connects in.
fn directions_of(shape: Shape) -> [Vector; 2] {
    match shape {
        Shape::Vertical => [UP, DOWN],
        Shape::Horizontal => [LEFT, RIGHT],
        Shape::CornerF => [DOWN, RIGHT],
        Shape::Corner7 => [DOWN, LEFT],
        Shape::CornerL => [UP, RIGHT],
        Shape::CornerJ => [UP, LEFT],
    }
}

/// How long a shape takes to print before the position factor is applied.
fn base_print_time(shape: Shape) -> u64 {
    match shape {
        Shape::Vertical => 2,
        Shape::Horizontal => 3,
        Shape::CornerF => 5,
        Shape::Corner7 => 7,
        Shape::CornerL => 11,
        Shape::CornerJ => 13,
    }
}

/// The shape of the tile at `point`, if it is a trace whose shape is known.
fn known_shape(grid: &Grid<Possible>, point: Point) -> Option<Shape> {
    match grid.get(point)?.value.as_slice() {
        // Exactly one possible shape means the tile is known.
        [shape] => Some(*shape),
        _ => None,
    }
}

/// Could a tile at `point` have this shape, given what its neighbors could be?
fn fits(grid: &Grid<Possible>, point: Point, shape: Shape) -> bool {
    for direction in DIRECTIONS {
        // What the neighbor on that side could be. Off the board counts the
        // same as an obstruction: nothing to connect to.
        let neighbor: &[Shape] = match grid.offset(point, direction) {
            Some(cell) => &cell.value,
            None => &[],
        };
        // A neighbor connects back to us if it reaches in the opposite direction.
        let back = Vector {
            dx: -direction.dx,
            dy: -direction.dy,
        };
        let reaches_back = |other: &Shape| directions_of(*other).contains(&back);

        if directions_of(shape).contains(&direction) {
            // We reach toward the neighbor, so it must be able to reach back.
            if !neighbor.iter().any(reaches_back) {
                return false;
            }
        } else {
            // We do not reach toward the neighbor, so it must be able to not
            // reach toward us. It cannot if every shape left for it does.
            if !neighbor.is_empty() && neighbor.iter().all(reaches_back) {
                return false;
            }
        }
    }
    true
}

// A record of changes to the grid: each point that changed and the shapes
// that were possible there before. Part 2 uses it to take a trial back.
type Changes = Vec<(Point, Possible)>;

/// Replace the shapes possible at `point`, recording what was there before.
fn set_possible(
    grid: &mut Grid<Possible>,
    point: Point,
    possible: Possible,
    changes: &mut Changes,
) {
    if let Some(cell) = grid.get_mut(point) {
        // mem::replace puts the new value in and hands us the old one.
        let before = std::mem::replace(&mut cell.value, possible);
        changes.push((point, before));
    }
}

/// Cross off shapes that cannot fit. Start with the tiles in `recheck`; when a
/// tile loses a shape, its neighbors go back on the list, because that may
/// rule out shapes for them too. Returns false if a trace ends up with no
/// possible shape, which means the board cannot be right.
fn cross_off(grid: &mut Grid<Possible>, mut recheck: Vec<Point>, changes: &mut Changes) -> bool {
    while let Some(point) = recheck.pop() {
        // Points off the board, obstructions and known traces have nothing
        // to cross off.
        let Some(cell) = grid.get(point) else {
            continue;
        };
        if cell.value.len() <= 1 {
            continue;
        }
        let mut still_possible = Vec::new();
        for &shape in &cell.value {
            if fits(grid, point, shape) {
                still_possible.push(shape);
            }
        }
        if still_possible.is_empty() {
            return false;
        }
        if still_possible.len() < cell.value.len() {
            set_possible(grid, point, still_possible, changes);
            recheck.extend(DIRECTIONS.map(|direction| point.shifted_by(direction)));
        }
    }
    true
}

/// Part 1: deduce every damaged trace that can only be one shape.
fn deduce(grid: &mut Grid<Possible>) {
    let every_point = grid.iter().map(|cell| cell.point).collect();
    // Part 1 has no use for the record of changes, or for the result: the
    // puzzle promises the sketch is of a board that can be right.
    cross_off(grid, every_point, &mut Vec::new());
}

/// Part 2's extra rule: does the trace through `start` close into a loop
/// that leaves other traces out?
fn closes_early(grid: &Grid<Possible>, start: Point, trace_count: usize) -> bool {
    let Some(shape) = known_shape(grid, start) else {
        return false;
    };
    // Walk along the trace, one known tile at a time, until we either fall
    // off the known part (no loop yet) or arrive back at the start.
    let mut previous = start;
    let mut current = start.shifted_by(directions_of(shape)[0]);
    let mut length = 1;
    while current != start {
        let Some(shape) = known_shape(grid, current) else {
            return false;
        };
        length += 1;
        // Leave by whichever of the two connections we did not arrive by.
        let [first, second] = directions_of(shape);
        let next = if current.shifted_by(first) == previous {
            current.shifted_by(second)
        } else {
            current.shifted_by(first)
        };
        previous = current;
        current = next;
    }
    length < trace_count
}

/// Narrow the tile at `point` down to `possible` and follow the consequences.
/// Returns false if that breaks a rule: a trace is left with no possible
/// shape, or a loop closes while leaving other traces out.
fn narrow(
    grid: &mut Grid<Possible>,
    point: Point,
    possible: Possible,
    trace_count: usize,
    changes: &mut Changes,
) -> bool {
    set_possible(grid, point, possible, changes);
    let neighbors = DIRECTIONS.map(|direction| point.shifted_by(direction));
    if !cross_off(grid, neighbors.to_vec(), changes) {
        return false;
    }
    // Only a tile that changed can have just closed a loop.
    for (changed, _) in changes.iter() {
        if closes_early(grid, *changed, trace_count) {
            return false;
        }
    }
    true
}

/// Put back everything a trial changed, most recent change first.
fn undo(grid: &mut Grid<Possible>, changes: Changes) {
    for (point, before) in changes.into_iter().rev() {
        if let Some(cell) = grid.get_mut(point) {
            cell.value = before;
        }
    }
}

/// Part 2: work out every damaged trace so that all the traces form one
/// closed loop. Returns whether every tile ended up known.
fn repair(grid: &mut Grid<Possible>) -> bool {
    deduce(grid);
    let points: Vec<Point> = grid.iter().map(|cell| cell.point).collect();
    let trace_count = grid.iter().filter(|cell| !cell.value.is_empty()).count();

    // Proof by contradiction, one tile and one shape at a time: suppose the
    // tile has that shape and follow the consequences. If they break a rule,
    // the tile cannot have that shape, so cross it off for good. Each shape
    // crossed off can unlock more, so keep going round until nothing changes.
    let mut progress = true;
    while progress {
        progress = false;
        for &point in &points {
            for shape in ALL_SHAPES {
                // Look afresh each time: earlier trials may have settled this tile.
                let Some(cell) = grid.get(point) else {
                    continue;
                };
                if cell.value.len() <= 1 {
                    break;
                }
                if !cell.value.contains(&shape) {
                    continue;
                }
                let mut others = cell.value.clone();
                others.retain(|&other| other != shape);

                // Suppose the tile has this shape, look, then put the board back.
                let mut trial = Vec::new();
                let consistent = narrow(grid, point, vec![shape], trace_count, &mut trial);
                undo(grid, trial);

                if !consistent {
                    // It cannot be this shape. If the other shapes break a
                    // rule as well, no repair exists.
                    if !narrow(grid, point, others, trace_count, &mut Vec::new()) {
                        return false;
                    }
                    progress = true;
                }
            }
        }
    }
    grid.iter().all(|cell| cell.value.len() <= 1)
}

/// Add up the print time of every tile whose shape is known.
fn print_time(grid: &Grid<Possible>) -> u64 {
    let mut total = 0;
    for cell in grid.iter() {
        if let Some(shape) = known_shape(grid, cell.point) {
            // Grid coordinates are never negative, so `as` loses nothing.
            let position_factor = 1 + cell.point.y as u64 + 1000 * cell.point.x as u64;
            total += base_print_time(shape) * position_factor;
        }
    }
    total
}

// Turn the sketch into a grid of the shapes each tile could be.
fn parse(text: &str) -> Result<Data, Box<dyn Error>> {
    let mut rows = Vec::new();
    for line in text.lines() {
        let mut row = Vec::new();
        for tile in line.chars() {
            let possible = match tile {
                '#' => vec![],
                '.' => ALL_SHAPES.to_vec(),
                '|' => vec![Shape::Vertical],
                '-' => vec![Shape::Horizontal],
                'F' => vec![Shape::CornerF],
                '7' => vec![Shape::Corner7],
                'L' => vec![Shape::CornerL],
                'J' => vec![Shape::CornerJ],
                _ => return Err(format!("Unrecognized tile: {tile}").into()),
            };
            row.push(possible);
        }
        rows.push(row);
    }
    Ok(Grid::new(rows)?)
}

// Deduce as many damaged traces as possible, then total the print time.
fn part1(grid: &Data) -> Answer {
    // We only borrow the parsed grid, so cross shapes off on our own copy.
    let mut grid = grid.clone();
    deduce(&mut grid);
    print_time(&grid)
}

// Repair the whole board into a single loop, then total the print time.
fn part2(grid: &Data) -> Answer {
    let mut grid = grid.clone();
    let repaired = repair(&mut grid);
    assert!(
        repaired,
        "every damaged trace should have exactly one shape that fits"
    );
    print_time(&grid)
}

fn main() -> Result<(), Box<dyn Error>> {
    aoc_2026::run("data/day09.txt", parse, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
...#..
......
F...F.
L..7..
......
...#..
";

    const SAMPLE_DEDUCED: &str = "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
";

    const TINY: &str = "\
F-7
|#|
L-J
";

    const LARGER: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";

    const LARGER_DEDUCED: &str = "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J
";

    const SAMPLE_REPAIRED: &str = "\
F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ
";

    const LARGER_REPAIRED: &str = "\
F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J
";

    // Draw the grid the way the puzzle does, to compare with its pictures.
    fn draw(grid: &Grid<Possible>) -> String {
        let mut picture = String::new();
        let mut y = 0;
        while let Some(row) = grid.row(y) {
            for cell in row {
                picture.push(match cell.value.as_slice() {
                    [] => '#',
                    [Shape::Vertical] => '|',
                    [Shape::Horizontal] => '-',
                    [Shape::CornerF] => 'F',
                    [Shape::Corner7] => '7',
                    [Shape::CornerL] => 'L',
                    [Shape::CornerJ] => 'J',
                    _ => '.',
                });
            }
            picture.push('\n');
            y += 1;
        }
        picture
    }

    #[test]
    fn deduce_matches_the_puzzle_pictures() -> Result<(), Box<dyn Error>> {
        let examples = [(SAMPLE, SAMPLE_DEDUCED), (LARGER, LARGER_DEDUCED)];
        for (sketch, expected) in examples {
            let mut grid = parse(sketch)?;
            deduce(&mut grid);
            assert_eq!(draw(&grid), expected);
        }
        Ok(())
    }

    #[test]
    fn part1_samples() -> Result<(), Box<dyn Error>> {
        let examples = [(SAMPLE, 290521), (TINY, 50104), (LARGER, 1853455)];
        for (sketch, expected) in examples {
            let data = parse(sketch)?;
            assert_eq!(part1(&data), expected);
        }
        Ok(())
    }

    #[test]
    fn repair_matches_the_puzzle_pictures() -> Result<(), Box<dyn Error>> {
        let examples = [(SAMPLE, SAMPLE_REPAIRED), (LARGER, LARGER_REPAIRED)];
        for (sketch, expected) in examples {
            let mut grid = parse(sketch)?;
            assert!(repair(&mut grid));
            assert_eq!(draw(&grid), expected);
        }
        Ok(())
    }

    #[test]
    fn part2_samples() -> Result<(), Box<dyn Error>> {
        let examples = [(SAMPLE, 662985), (LARGER, 2663193)];
        for (sketch, expected) in examples {
            let data = parse(sketch)?;
            assert_eq!(part2(&data), expected);
        }
        Ok(())
    }
}
