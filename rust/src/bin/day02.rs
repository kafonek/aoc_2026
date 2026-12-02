//! Day 2: follow repeating colored waypoints and count the distance traveled.

use std::error::Error;

const COLORS: &str = "roygbv";
type Data = Vec<usize>;
type Answer = u128;

// Turn file bytes into color positions: red is 0, orange is 1, and so on.
fn parse(bytes: &[u8]) -> Result<Data, Box<dyn Error>> {
    let text = std::str::from_utf8(bytes)?;
    let mut data = Vec::new();
    for color in text.trim().chars() {
        let position = COLORS
            .find(color)
            .ok_or_else(|| format!("Unknown waypoint color: {color}"))?;
        data.push(position);
    }
    Ok(data)
}

// The robot always moves forward, even when asked for its current color.
fn forward_distance(current: usize, destination: usize) -> usize {
    if destination > current {
        destination - current
    } else {
        COLORS.len() - current + destination
    }
}

fn part1(program: &Data) -> Answer {
    let mut current = 0; // Start at red.
    let mut distance = 0;
    for &destination in program {
        distance += forward_distance(current, destination) as Answer;
        current = destination;
    }
    distance
}

fn part2(program: &Data) -> Answer {
    // Count how many times we can still ask for each color.
    let mut counts = [0_usize; COLORS.len()];
    for &color in program {
        counts[color] += 1;
    }

    let mut current = 0; // Start at red.
    let mut distance = 0;
    for _ in program {
        // Choose the color that takes us furthest among those still available.
        let mut destination = current;
        let mut longest_distance = 0;
        for (color, &remaining) in counts.iter().enumerate() {
            if remaining == 0 {
                continue;
            }
            let steps = forward_distance(current, color);
            if steps > longest_distance {
                destination = color;
                longest_distance = steps;
            }
        }

        // Use that instruction and move the robot.
        counts[destination] -= 1;
        distance += longest_distance as Answer;
        current = destination;
    }
    distance
}

fn main() -> Result<(), Box<dyn Error>> {
    aoc_2026::run("data/samples/day02.txt", parse, part1, part2)
}
