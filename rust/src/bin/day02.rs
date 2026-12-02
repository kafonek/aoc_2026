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

fn part1(program: &Data) -> Answer {
    let mut current = 0; // Start at red.
    let mut distance = 0;
    for &next in program {
        // Wrap around the six colors when the next color is behind us.
        let mut steps = (next + COLORS.len() - current) % COLORS.len();
        if steps == 0 {
            steps = COLORS.len(); // The next matching waypoint is a full cycle away.
        }
        distance += steps as Answer;
        current = next;
    }
    distance
}

fn part2(program: &Data) -> Answer {
    // Each index holds the number of instructions left for that color.
    let mut counts = [0_usize; COLORS.len()];
    for &color in program {
        counts[color] += 1;
    }

    let mut current = 0; // Start at red.
    let mut distance = 0;
    for _ in program {
        // Try the longest move first, consuming one available instruction.
        for steps in (1..=COLORS.len()).rev() {
            let next = (current + steps) % COLORS.len();
            if counts[next] > 0 {
                counts[next] -= 1;
                distance += steps as Answer;
                current = next;
                break;
            }
        }
    }
    distance
}

fn main() -> Result<(), Box<dyn Error>> {
    aoc_2026::run("data/samples/day02.txt", parse, part1, part2)
}
