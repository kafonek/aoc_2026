//! Day 2: follow repeating colored waypoints and count the distance traveled.

use cached::macros::cached;
use std::{collections::HashMap, error::Error};
use strum::{EnumCount, EnumIter, IntoEnumIterator};

#[derive(Clone, Copy, Hash, PartialEq, Eq, EnumCount, EnumIter)]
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

// Remember each pair's distance after its first use.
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

// The original instructions, in the order they appear in the file.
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
    let mut waypoints = Color::iter().cycle();
    waypoints.next(); // The robot starts on the first red waypoint.

    let mut distance = 0;
    for &destination in program {
        // Walk forward until we reach the requested color.
        for waypoint in waypoints.by_ref() {
            distance += 1;
            if waypoint == destination {
                break;
            }
        }
    }
    distance
}

fn part2(program: &Data) -> Answer {
    // Forget the original order: put the instructions in a bag, counted by color.
    // For example, "rybryb" gives us two reds, two yellows, and two blues.
    let mut bag: HashMap<Color, usize> = HashMap::new();
    for &color in program {
        *bag.entry(color).or_insert(0) += 1;
    }

    // Repeating a color gives the longest move: a full lap of six steps.
    // Use up that color, then switch to the furthest available color.
    // Each group adds the distance to reach it, plus six per remaining instruction.
    // Starting at red, this visits red first, then the other colors in reverse order.
    let greedy_order = std::iter::once(Color::Red).chain(Color::iter().skip(1).rev());

    let mut current_color = Color::Red;
    let mut total_distance = 0;
    for color in greedy_order {
        let Some(&instruction_count) = bag.get(&color) else {
            continue; // Skip colors with no instructions.
        };

        // Reach this color, then use its remaining instructions for full laps.
        total_distance += forward_distance(current_color, color) as Answer;
        total_distance += (instruction_count - 1) as Answer * Color::COUNT as Answer;
        current_color = color;
    }

    total_distance
}

fn main() -> Result<(), Box<dyn Error>> {
    aoc_2026::run("data/samples/day02.txt", parse, part1, part2)
}
