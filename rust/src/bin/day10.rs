//! Day 10: steer groups of robots to their shelters in the fewest moves.
//! https://adventofcode.com/2026/day/10
//!
//! Both parts are shortest-path problems; what changes is what we are finding
//! a path through. In part 1 each robot is steered on its own, so it is a path
//! through the map, and breadth-first search finds it. In part 2 one
//! instruction moves every robot at once, so a "place" in the search is where
//! all the robots are together, and there are far too many of those to visit
//! them all. A* search copes by trying the most promising places first. It
//! needs an estimate of the moves still to go that is never too high; ours is
//! the distance home of whichever robot is furthest from its shelter, which
//! part 1 has already worked out.
//! https://en.wikipedia.org/wiki/Breadth-first_search
//! https://en.wikipedia.org/wiki/State_space_search
//! https://en.wikipedia.org/wiki/A*_search_algorithm
//!
//! Cost: part 1 visits every path tile once. Part 2 depends on how good the
//! estimate is rather than on the size of the map: our 12-robot region has
//! trillions of possible arrangements, and the search looks at about a hundred
//! thousand of them.

use aoc_2026::grid::{Grid, Point, Vector};
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    error::Error,
};

// Each day's problem has three general steps:
// read(path) -> text
// parse(text) -> Data type
// solve(Data type) -> Answer type
//
// One grid per region.
type Data = Vec<Region>;
// A product of move counts, which can grow large.
type Answer = u128;

type Region = Grid<Tile>;

// The four instructions, as one step each. y grows downward, so up is -1.
const DIRECTIONS: [Vector; 4] = [
    Vector { dx: 0, dy: -1 },
    Vector { dx: 0, dy: 1 },
    Vector { dx: -1, dy: 0 },
    Vector { dx: 1, dy: 0 },
];

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tile {
    Path,
    Crystal,
    // A robot's starting position, which is also a path.
    Robot,
    Shelter,
}

/// Where each robot starts, in reading order.
fn robots_in(region: &Region) -> Vec<Point> {
    let mut robots = Vec::new();
    for cell in region.iter() {
        if cell.value == Tile::Robot {
            robots.push(cell.point);
        }
    }
    robots
}

/// How many moves each tile is from its nearest shelter.
/// Breadth-first search, run outward from the shelters: first the shelters
/// themselves, then every tile one move away, then two moves away, so each
/// tile is first reached by a shortest route. Tiles that cannot reach a
/// shelter are left out.
fn moves_to_shelter(region: &Region) -> HashMap<Point, u64> {
    let mut distances = HashMap::new();
    // Tiles whose neighbors still need visiting, nearest first.
    let mut queue = VecDeque::new();
    for cell in region.iter() {
        if cell.value == Tile::Shelter {
            distances.insert(cell.point, 0);
            queue.push_back((cell.point, 0));
        }
    }
    while let Some((point, moves)) = queue.pop_front() {
        for neighbor in point.neighbors() {
            let Some(cell) = region.get(neighbor) else {
                continue;
            };
            // Robots never move onto crystals.
            if cell.value == Tile::Crystal || distances.contains_key(&neighbor) {
                continue;
            }
            distances.insert(neighbor, moves + 1);
            queue.push_back((neighbor, moves + 1));
        }
    }
    distances
}

/// Part 1: the fewest instructions that put every robot in the region on a
/// shelter when each robot is steered on its own.
///
/// In our maps every robot is walled in with one shelter of its own, so
/// robots never compete for a shelter or get in each other's way, and each
/// can simply walk to its nearest shelter. Both parts rely on that.
fn fewest_instructions(region: &Region) -> u64 {
    let distances = moves_to_shelter(region);
    let mut total = 0;
    for robot in robots_in(region) {
        total += distances
            .get(&robot)
            .expect("every robot should be able to reach a shelter");
    }
    total
}

/// Where the robots end up after one broadcast instruction.
fn broadcast(region: &Region, robots: &[Point], direction: Vector) -> Vec<Point> {
    let mut moved = Vec::new();
    for &robot in robots {
        let ahead = robot.shifted_by(direction);
        let blocked = region
            .get(ahead)
            .is_none_or(|cell| cell.value == Tile::Crystal);
        // A robot that cannot follow the instruction stays where it is.
        moved.push(if blocked { robot } else { ahead });
    }
    moved
}

/// Part 2: the fewest broadcast instructions that leave every robot in the
/// region on a shelter at the same time.
fn fewest_broadcasts(region: &Region) -> u64 {
    let distances = moves_to_shelter(region);
    // However the robots are arranged, they need at least as many more
    // instructions as the robot furthest from its shelter needs moves. Zero
    // means every robot is on a shelter.
    let at_least = |robots: &[Point]| -> u64 {
        let furthest = robots.iter().map(|robot| distances.get(robot)).max();
        *furthest
            .flatten()
            .expect("every robot should be able to reach a shelter")
    };

    // A* search. Each entry is an arrangement of the robots we know how to
    // reach: (fewest instructions any plan through it could total, the
    // instructions used so far, where the robots are). BinaryHeap hands back
    // its largest entry and we want the smallest total, so Reverse flips the
    // order.
    let start = robots_in(region);
    let mut to_explore = BinaryHeap::from([Reverse((at_least(&start), 0, start))]);
    // Arrangements already explored. The estimate drops by at most one per
    // instruction, which guarantees that the first time an arrangement comes
    // off the heap, it got there by a shortest route.
    let mut explored = HashSet::new();
    while let Some(Reverse((_, instructions, robots))) = to_explore.pop() {
        if at_least(&robots) == 0 {
            return instructions;
        }
        // clone: the set keeps one copy while we go on using ours. insert
        // returns false for an arrangement that is already in the set.
        if !explored.insert(robots.clone()) {
            continue;
        }
        for direction in DIRECTIONS {
            let moved = broadcast(region, &robots, direction);
            if !explored.contains(&moved) {
                let total = instructions + 1 + at_least(&moved);
                to_explore.push(Reverse((total, instructions + 1, moved)));
            }
        }
    }
    panic!("the robots should be able to reach their shelters together")
}

// Turn the map into one grid of tiles per region.
fn parse(text: &str) -> Result<Data, Box<dyn Error>> {
    let mut regions = Vec::new();
    // Regions are separated by blank lines.
    for block in text.trim().split("\n\n") {
        let mut rows = Vec::new();
        for line in block.lines() {
            let mut row = Vec::new();
            for tile in line.chars() {
                row.push(match tile {
                    '.' => Tile::Path,
                    '#' => Tile::Crystal,
                    '@' => Tile::Robot,
                    'S' => Tile::Shelter,
                    _ => return Err(format!("Unrecognized tile: {tile}").into()),
                });
            }
            rows.push(row);
        }
        regions.push(Grid::new(rows)?);
    }
    Ok(regions)
}

// Multiply together the fewest instructions each region needs.
fn part1(regions: &Data) -> Answer {
    let mut product = 1;
    for region in regions {
        product *= u128::from(fewest_instructions(region));
    }
    product
}

// Multiply together the fewest broadcast instructions each region needs.
fn part2(regions: &Data) -> Answer {
    let mut product = 1;
    for region in regions {
        product *= u128::from(fewest_broadcasts(region));
    }
    product
}

fn main() -> Result<(), Box<dyn Error>> {
    aoc_2026::run("data/day10.txt", parse, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

    #[test]
    fn fewest_instructions_per_region() -> Result<(), Box<dyn Error>> {
        let regions = parse(SAMPLE)?;
        let fewest: Vec<u64> = regions.iter().map(fewest_instructions).collect();
        assert_eq!(fewest, [28, 36, 48]);
        Ok(())
    }

    #[test]
    fn part1_sample() -> Result<(), Box<dyn Error>> {
        let data = parse(SAMPLE)?;
        let answer = part1(&data);
        assert_eq!(answer, 48384);
        Ok(())
    }

    #[test]
    fn fewest_broadcasts_per_region() -> Result<(), Box<dyn Error>> {
        let regions = parse(SAMPLE)?;
        let fewest: Vec<u64> = regions.iter().map(fewest_broadcasts).collect();
        assert_eq!(fewest, [21, 16, 34]);
        Ok(())
    }

    #[test]
    fn part2_sample() -> Result<(), Box<dyn Error>> {
        let data = parse(SAMPLE)?;
        let answer = part2(&data);
        // The puzzle gives the three regions' counts; this is their product.
        assert_eq!(answer, 21 * 16 * 34);
        Ok(())
    }
}
