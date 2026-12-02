//! Day 2: follow repeating colored waypoints and count the distance traveled.

use cached::macros::cached;
use std::error::Error;
use strum::{EnumCount, EnumIter, IntoEnumIterator};

#[derive(Clone, Copy, Hash, PartialEq, Eq, EnumIter, EnumCount)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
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
        Color::COUNT - start_position + end_position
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
    let mut instructions_left = [0_usize; Color::COUNT];
    for &color in program {
        instructions_left[color as usize] += 1;
    }

    let mut current = Color::Red;
    let mut distance = 0;
    for _ in 0..program.len() {
        // Each remaining color offers one possible next waypoint.
        let next_waypoints = Color::iter().filter(|&color| instructions_left[color as usize] > 0);

        // Choose whichever next waypoint is furthest ahead.
        let destination = next_waypoints
            .max_by_key(|&color| forward_distance(current, color))
            .expect("An instruction remains for every move");

        distance += forward_distance(current, destination) as Answer;
        instructions_left[destination as usize] -= 1;
        current = destination;
    }
    distance
}

fn main() -> Result<(), Box<dyn Error>> {
    aoc_2026::run("data/samples/day02.txt", parse, part1, part2)
}
