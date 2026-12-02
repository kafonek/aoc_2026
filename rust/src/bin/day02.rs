//! Day 2: follow repeating colored waypoints and count the distance traveled.

use cached::macros::cached;
use std::{collections::HashMap, error::Error};
use strum::EnumCount;

#[derive(Clone, Copy, Hash, PartialEq, Eq, EnumCount)]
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
    let mut current = Color::Red;
    let mut distance = 0;
    for &destination in program {
        distance += forward_distance(current, destination) as Answer;
        current = destination;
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

    let mut current_color = Color::Red;
    let mut total_distance = 0;

    while !bag.is_empty() {
        // Which colors can we still ask the robot to visit?
        let available_colors = bag.keys().copied();

        // Pick the instruction that moves the robot furthest on this move.
        let chosen_color = available_colors
            .max_by_key(|&color| forward_distance(current_color, color))
            .expect("A nonempty bag has at least one available color");

        // Use up one instruction and move to the next waypoint of that color.
        let remaining = bag
            .get_mut(&chosen_color)
            .expect("The chosen color came from the bag");
        *remaining -= 1;
        if *remaining == 0 {
            bag.remove(&chosen_color);
        }
        total_distance += forward_distance(current_color, chosen_color) as Answer;
        current_color = chosen_color;
    }

    total_distance
}

fn main() -> Result<(), Box<dyn Error>> {
    aoc_2026::run("data/samples/day02.txt", parse, part1, part2)
}
