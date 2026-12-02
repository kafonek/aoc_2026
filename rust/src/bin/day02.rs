//! Day 2: follow repeating colored waypoints and count the distance traveled.

use cached::macros::cached;
use std::error::Error;

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Color {
    const ALL: [Self; 6] = [
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Blue,
        Self::Violet,
    ];
}

impl TryFrom<char> for Color {
    type Error = String;

    fn try_from(letter: char) -> Result<Self, Self::Error> {
        match letter {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(format!("Unknown waypoint color: {letter}")),
        }
    }
}

// Remember each pair's distance after its first use, across both parts.
#[cached]
fn forward_distance(source: Color, destination: Color) -> usize {
    let start_position = source as usize;
    let end_position = destination as usize;
    if end_position > start_position {
        end_position - start_position
    } else {
        // Always move forward, even when asked for the current color.
        Color::ALL.len() - start_position + end_position
    }
}

type Data = Vec<Color>;
type Answer = u128;

// Turn file bytes into the sequence of colors the robot should visit.
fn parse(bytes: &[u8]) -> Result<Data, Box<dyn Error>> {
    let text = std::str::from_utf8(bytes)?;
    let mut data = Vec::new();
    for letter in text.trim().chars() {
        data.push(Color::try_from(letter)?);
    }
    Ok(data)
}

fn part1(program: &Data) -> Answer {
    let mut current = Color::Red;
    let mut distance = 0;
    for &destination in program {
        distance += forward_distance(current, destination) as Answer;
        current = destination;
    }
    distance
}

fn part2(program: &Data) -> Answer {
    // Count how many times we can still ask for each color.
    let mut counts = [0_usize; Color::ALL.len()];
    for &color in program {
        counts[color as usize] += 1;
    }

    let mut current = Color::Red;
    let mut distance = 0;
    for _ in program {
        // Choose the color that takes us furthest among those still available.
        let mut destination = current;
        let mut longest_distance = 0;
        for color in Color::ALL {
            if counts[color as usize] == 0 {
                continue;
            }
            let steps = forward_distance(current, color);
            if steps > longest_distance {
                destination = color;
                longest_distance = steps;
            }
        }

        // Use that instruction and move the robot.
        counts[destination as usize] -= 1;
        distance += longest_distance as Answer;
        current = destination;
    }
    distance
}

fn main() -> Result<(), Box<dyn Error>> {
    aoc_2026::run("data/samples/day02.txt", parse, part1, part2)
}
