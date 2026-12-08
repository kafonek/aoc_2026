//! Day 6: find the middle light of a tangled square grid of lights.
//! https://adventofcode.com/2026/day/6
//!
//! This is inherently a graph theory problem. The wiring is a grid, but we are
//! only told which lights connect, not where they are. Breadth-first search
//! measures how many wires apart two lights are, and those distances are enough
//! to find the middle (the one light equally far from all four corners) and,
//! in part 2, to work out every light's coordinates.
//! https://en.wikipedia.org/wiki/Breadth-first_search
//! https://en.wikipedia.org/wiki/Graph_center
//!
//! Cost: one search visits every light and wire once. Part 1 runs four searches
//! (one per corner) and part 2 runs two, so the work grows in step with the grid.

use aoc_2026::grid::{Point, Vector};
use std::{
    collections::{HashMap, HashSet, VecDeque, hash_map::Entry},
    error::Error,
};

// Each day's problem has three general steps:
// read(path) -> text
// parse(text) -> Data type
// solve(Data type) -> Answer type
type Data = Wiring;
// Part 2's answer is a coordinate pair such as "12,22", so both parts answer in text.
type Answer = String;

type LightId = u32;

// A number of wires. Signed, like the grid's coordinates, because part 2 turns
// distances into positions with additions and subtractions.
type Distance = i64;

// Part 2: the lights that fix the grid's orientation, and where each must sit.
const ANCHORS: [(LightId, Point); 3] = [
    (1, Point { x: 47, y: 30 }),
    (2, Point { x: 29, y: 59 }),
    (3, Point { x: 56, y: 35 }),
];
// Part 2: the light whose coordinates we want.
const TARGET_LIGHT: LightId = 2026;

// For every light, the set of lights it is wired to. Each wire is stored in
// both directions, so "1-2" lets us look up 2 from 1 and 1 from 2.
type Wiring = HashMap<LightId, HashSet<LightId>>;

/// Count the wires on the shortest route from `start` to every light.
/// Breadth-first search: visit the start, then its neighbors, then their
/// neighbors, so each light is first reached by a shortest route.
fn distances_from(wiring: &Wiring, start: LightId) -> HashMap<LightId, Distance> {
    let mut distances = HashMap::from([(start, 0)]);
    // Lights whose neighbors still need visiting, nearest first.
    let mut queue = VecDeque::from([(start, 0)]);
    while let Some((light, distance)) = queue.pop_front() {
        let Some(neighbors) = wiring.get(&light) else {
            continue;
        };
        for &neighbor in neighbors {
            // entry looks the neighbor up once: Vacant means it has no distance yet.
            if let Entry::Vacant(unvisited) = distances.entry(neighbor) {
                unvisited.insert(distance + 1);
                queue.push_back((neighbor, distance + 1));
            }
        }
    }
    distances
}

/// The four corner lights, smallest ID first; None unless there are exactly four.
fn corner_lights(wiring: &Wiring) -> Option<Vec<LightId>> {
    // Only the four corners of a grid have exactly two wires.
    let mut corners = Vec::new();
    for (&light, neighbors) in wiring {
        if neighbors.len() == 2 {
            corners.push(light);
        }
    }
    if corners.len() != 4 {
        return None;
    }
    // A HashMap has no fixed order; sorting makes every run pick the same corners.
    corners.sort();
    Some(corners)
}

/// The light that is the same number of wires from all four corners.
/// Returns None when the wiring is not a square grid with a single middle.
fn middle_light(wiring: &Wiring) -> Option<LightId> {
    let corners = corner_lights(wiring)?;

    let mut corner_distances = Vec::new();
    for &corner in &corners {
        corner_distances.push(distances_from(wiring, corner));
    }

    // Being equally far from the two top corners puts a light in the middle
    // column; equally far from a top and a bottom corner puts it in the middle
    // row. Only the middle light is equally far from all four.
    // split_first separates the first corner's distances from the other three.
    let (first, others) = corner_distances.split_first()?;
    for &light in wiring.keys() {
        let distance = first.get(&light);
        if others
            .iter()
            .all(|distances| distances.get(&light) == distance)
        {
            return Some(light);
        }
    }
    None
}

/// Untangle the grid: give every light an (x, y) position, with one corner at
/// (0, 0) and a neighboring corner further along the x axis. Which corners get
/// picked is arbitrary, so the result may still be flipped or rotated.
fn untangled_positions(wiring: &Wiring) -> Option<HashMap<LightId, Point>> {
    let corners = corner_lights(wiring)?;
    let (&origin, other_corners) = corners.split_first()?;
    let from_origin = distances_from(wiring, origin);

    // The nearest other corner is at the far end of one edge from the origin.
    // That edge becomes the x axis, and its length is the grid's width.
    let &x_corner = other_corners
        .iter()
        .min_by_key(|&corner| from_origin.get(corner))?;
    let width = *from_origin.get(&x_corner)?;
    let from_x_corner = distances_from(wiring, x_corner);

    let mut positions = HashMap::new();
    for &light in wiring.keys() {
        // A light at (x, y) is x + y wires from the origin corner at (0, 0)
        // and (width - x) + y wires from the corner at (width, 0).
        // Subtracting those two facts gives x; adding them gives y.
        let to_origin = *from_origin.get(&light)?;
        let to_x_corner = *from_x_corner.get(&light)?;
        let position = Point {
            x: (to_origin - to_x_corner + width) / 2,
            y: (to_origin + to_x_corner - width) / 2,
        };
        positions.insert(light, position);
    }
    Some(positions)
}

/// One of the eight ways to flip and rotate a square grid: optionally swap the
/// axes, then optionally mirror each axis (a sign of -1).
fn reoriented(point: Point, swap_axes: bool, x_sign: i64, y_sign: i64) -> Point {
    let (x, y) = if swap_axes {
        (point.y, point.x)
    } else {
        (point.x, point.y)
    };
    Point {
        x: x * x_sign,
        y: y * y_sign,
    }
}

/// Where `light` ends up once the grid is flipped, rotated, and slid so that
/// every anchor light sits on its required position.
fn light_position(wiring: &Wiring, anchors: &[(LightId, Point)], light: LightId) -> Option<Point> {
    let positions = untangled_positions(wiring)?;
    let &(first_anchor, first_target) = anchors.first()?;

    // Try all eight orientations and keep the one where every anchor lines up.
    for swap_axes in [false, true] {
        for x_sign in [1, -1] {
            for y_sign in [1, -1] {
                // Slide the grid so the first anchor lands on its target.
                let first = reoriented(*positions.get(&first_anchor)?, swap_axes, x_sign, y_sign);
                let slide = Vector::between(first, first_target);

                let mut anchors_line_up = true;
                for &(anchor, target) in anchors {
                    let turned = reoriented(*positions.get(&anchor)?, swap_axes, x_sign, y_sign);
                    if turned.shifted_by(slide) != target {
                        anchors_line_up = false;
                        break;
                    }
                }
                if anchors_line_up {
                    let turned = reoriented(*positions.get(&light)?, swap_axes, x_sign, y_sign);
                    return Some(turned.shifted_by(slide));
                }
            }
        }
    }
    None
}

// Turn file text into the wiring: each line is "light-neighbor,neighbor,...".
fn parse(text: &str) -> Result<Data, Box<dyn Error>> {
    let mut wiring = Wiring::new();
    for line in text.lines() {
        let (light, neighbors) = line
            .split_once('-')
            .ok_or_else(|| format!("Expected light-neighbors: {line}"))?;
        let light: LightId = light.parse()?;
        for neighbor in neighbors.split(',') {
            let neighbor: LightId = neighbor.parse()?;
            // entry(...).or_default() finds the light's set, creating an empty one first if needed.
            wiring.entry(light).or_default().insert(neighbor);
            wiring.entry(neighbor).or_default().insert(light);
        }
    }
    Ok(wiring)
}

// Find the ID of the light in the middle of the grid.
fn part1(wiring: &Data) -> Answer {
    // Invariant from the puzzle: the lights form a square grid with an exact
    // middle, so a middle light always exists for valid input.
    let middle =
        middle_light(wiring).expect("a square grid of lights should have one middle light");
    middle.to_string()
}

// Find the coordinates of light 2026 once the grid is oriented by the anchors.
fn part2(wiring: &Data) -> Answer {
    // Invariant from the puzzle: the grid can be oriented to fit all three
    // anchors, and the target light is part of it.
    let position = light_position(wiring, &ANCHORS, TARGET_LIGHT)
        .expect("the anchors should fix one orientation that contains the target light");
    format!("{},{}", position.x, position.y)
}

fn main() -> Result<(), Box<dyn Error>> {
    aoc_2026::run("data/day06.txt", parse, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn part1_sample() -> Result<(), Box<dyn Error>> {
        let data = parse(SAMPLE)?;
        let answer = part1(&data);
        assert_eq!(answer, "6");
        Ok(())
    }

    #[test]
    fn part2_sample() -> Result<(), Box<dyn Error>> {
        let data = parse(SAMPLE)?;
        let anchors = [
            (1, Point { x: 11, y: 20 }),
            (2, Point { x: 10, y: 22 }),
            (3, Point { x: 12, y: 20 }),
        ];
        let position = light_position(&data, &anchors, 7);
        assert_eq!(position, Some(Point { x: 12, y: 22 }));
        Ok(())
    }
}
