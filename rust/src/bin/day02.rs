//! Day 2: follow repeating colored waypoints and count the distance traveled.
//! https://adventofcode.com/2026/day/2

use counter::Counter;
use std::error::Error;
use strum::{EnumCount, EnumIter, EnumString, IntoEnumIterator};

// Each day's problem has three general steps:
// read(path) -> bytes
// parse(bytes) -> Data type
// solve(Data type) -> Answer type
type Data = Vec<Color>;
type Answer = u128;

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

// Turn file bytes into the sequence of colors the robot should visit.
fn parse(bytes: &[u8]) -> Result<Data, Box<dyn Error>> {
    let text = std::str::from_utf8(bytes)?;
    let mut data = Vec::new();
    for letter in text.trim().chars() {
        data.push(letter.to_string().parse::<Color>()?);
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
        total_distance += forward_distance(current_color, color) as Answer;
        total_distance += (instruction_count - 1) as Answer * Color::COUNT as Answer;
        current_color = color;
    }

    total_distance
}

fn main() -> Result<(), Box<dyn Error>> {
    aoc_2026::run("data/samples/day02.txt", parse, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use aoc_2026::read_file;
    use std::path::Path;

    #[test]
    fn part1_sample() -> Result<(), Box<dyn Error>> {
        let input_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/samples/day02.txt");
        let bytes = read_file(&input_path)?;
        let data = parse(&bytes)?;
        let answer = part1(&data);
        assert_eq!(answer, 16);
        Ok(())
    }

    #[test]
    fn part2_sample() -> Result<(), Box<dyn Error>> {
        let input_path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/samples/day02_part2.txt");
        let bytes = read_file(&input_path)?;
        let data = parse(&bytes)?;
        let answer = part2(&data);
        assert_eq!(answer, 32);
        Ok(())
    }

    #[test]
    fn part1_additional_examples() {
        for (program, expected) in [("roygbv", 11), ("vbgyor", 30), ("vvvvvv", 35)] {
            let data = parse(program.as_bytes()).unwrap();
            let answer = part1(&data);
            assert_eq!(answer, expected, "program: {program}");
        }
    }

    #[test]
    fn part2_additional_examples() {
        for (program, expected) in [
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ] {
            let data = parse(program.as_bytes()).unwrap();
            let answer = part2(&data);
            assert_eq!(answer, expected, "program: {program}");
        }
    }
}
