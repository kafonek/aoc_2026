//! Day 2: measure travel along repeating colored waypoints.
//! https://adventofcode.com/2026/day/2
//!
//! Part 1 is a simulation on a cycle: follow the instructions one at a time on
//! a track whose positions wrap around (modular arithmetic, like the hours on a
//! clock). Part 2 turns into a greedy algorithm, where the answer is built by
//! always taking the best available next step.
//! https://en.wikipedia.org/wiki/Modular_arithmetic
//! https://en.wikipedia.org/wiki/Greedy_algorithm
//!
//! Cost: part 1 takes one step per waypoint walked, so its work grows with the
//! distance travelled. Part 2 only counts the instructions by color: one pass.

use counter::Counter;
use std::error::Error;
use strum::{EnumCount, EnumIter, EnumString, IntoEnumIterator};

// Each day's problem has three general steps:
// read(path) -> text
// parse(text) -> Data type
// solve(Data type) -> Answer type
type Data = Vec<Color>;
type Answer = u128;

// The six waypoint colors in track order. Each number is the color's position
// on the track, and `color as usize` reads that position.
// strum's derives write the repetitive parts for us: EnumString turns "r" into
// Color::Red when parsing, EnumIter visits the colors in order, and EnumCount
// provides Color::COUNT (6).
#[derive(Clone, Copy, Hash, PartialEq, Eq, EnumCount, EnumIter, EnumString)]
enum Color {
    #[strum(serialize = "r")]
    Red = 0,
    #[strum(serialize = "o")]
    Orange = 1,
    #[strum(serialize = "y")]
    Yellow = 2,
    #[strum(serialize = "g")]
    Green = 3,
    #[strum(serialize = "b")]
    Blue = 4,
    #[strum(serialize = "v")]
    Violet = 5,
}

/// How many steps forward along the track from one color to another.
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

// Turn file text into the sequence of colors the robot should visit.
fn parse(text: &str) -> Result<Data, Box<dyn Error>> {
    let mut data = Vec::new();
    for letter in text.trim().chars() {
        // parse() works on text, so each letter becomes a one-letter String first.
        data.push(letter.to_string().parse::<Color>()?);
    }
    Ok(data)
}

// Follow the instructions in their original order and total the distance.
fn part1(program: &Data) -> Answer {
    let mut waypoints = Color::iter().cycle();
    waypoints.next(); // The robot starts on the first red waypoint.

    let mut total_distance = 0;
    for &destination in program {
        // Walk forward until we reach the requested color.
        for waypoint in waypoints.by_ref() {
            total_distance += 1;
            if waypoint == destination {
                break;
            }
        }
    }
    total_distance
}

// Rearrange instructions by always choosing the furthest available next waypoint.
fn part2(program: &Data) -> Answer {
    // Forget the original order: put the instructions in a bag, counted by color.
    // For example, "rybryb" gives us two reds, two yellows, and two blues.
    let bag: Counter<Color> = program.iter().copied().collect();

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
        // usize to u128 never loses information, so `as` is safe here.
        let distance_to_color = forward_distance(current_color, color) as Answer;
        let repeat_distance = (instruction_count - 1) as Answer * Color::COUNT as Answer;
        total_distance += distance_to_color + repeat_distance;
        current_color = color;
    }

    total_distance
}

fn main() -> Result<(), Box<dyn Error>> {
    aoc_2026::run("data/day02.txt", parse, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_sample() -> Result<(), Box<dyn Error>> {
        let input = "obbvb";
        let data = parse(input)?;
        let answer = part1(&data);
        assert_eq!(answer, 16);
        Ok(())
    }

    #[test]
    fn part1_additional_examples() -> Result<(), Box<dyn Error>> {
        for (program, expected) in [("roygbv", 11), ("vbgyor", 30), ("vvvvvv", 35)] {
            let data = parse(program)?;
            let answer = part1(&data);
            assert_eq!(answer, expected, "program: {program}");
        }
        Ok(())
    }

    #[test]
    fn part2_sample() -> Result<(), Box<dyn Error>> {
        let input = "rybryb";
        let data = parse(input)?;
        let answer = part2(&data);
        assert_eq!(answer, 32);
        Ok(())
    }

    #[test]
    fn part2_additional_examples() -> Result<(), Box<dyn Error>> {
        for (program, expected) in [
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ] {
            let data = parse(program)?;
            let answer = part2(&data);
            assert_eq!(answer, expected, "program: {program}");
        }
        Ok(())
    }
}
