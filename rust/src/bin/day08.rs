//! Day 8: grow a seed into a long string and read the password out of it.
//! https://adventofcode.com/2026/day/8
//!
//! The trick here is that the string is defined in terms of itself: every
//! letter past the seed is a copy of one earlier letter. Part 1 is small enough
//! to simply build the string. Part 2 asks for letters 100 trillion places in,
//! far too many to build, so we work backwards instead: find which step wrote
//! a letter, jump to the letter it was copied from, and repeat until we land
//! in the seed. Finding the step is quick because the steps add 1, 2, 3, ...
//! letters, and the running totals of that are the triangular numbers.
//! https://en.wikipedia.org/wiki/Recursive_definition
//! https://en.wikipedia.org/wiki/Triangular_number
//!
//! Cost: part 1 touches every letter up to the end of the password. In part 2
//! each jump back lands near the square root of where it started, so even from
//! 100 trillion a letter reaches the seed in about half a dozen jumps.

use std::error::Error;

// Each day's problem has three general steps:
// read(path) -> text
// parse(text) -> Data type
// solve(Data type) -> Answer type
type Data = Parameters;
// The answer is the password itself, so it is text.
type Answer = String;

#[derive(Debug, PartialEq)]
struct Parameters {
    seed: String,
    // Where the password begins, counting the first letter as 1.
    // u64 because part 2 moves the start past 100 trillion, too big for 32 bits.
    password_start: u64,
    password_length: u64,
}

// Part 2: the amount the Elves forgot to add to the password start.
const FORGOTTEN_OFFSET: u64 = 100_000_000_000_000;

/// Run one step of the extension algorithm: copy the `step` letters that start
/// at letter number `step` onto the end of the string, in reverse order.
fn extend_once(letters: &mut Vec<char>, step: usize) {
    // The puzzle counts letters from 1 and Rust counts from 0, so letter
    // number `step` sits at index `step - 1`.
    let first = step - 1;
    for index in (first..first + step).rev() {
        letters.push(letters[index]);
    }
}

/// Run whole steps of the extension algorithm on the seed until the string
/// has at least `length` letters.
fn extend_to_length(seed: &str, length: usize) -> Vec<char> {
    let mut letters: Vec<char> = seed.chars().collect();
    let mut step = 1;
    while letters.len() < length {
        extend_once(&mut letters, step);
        step += 1;
    }
    letters
}

/// The letter at `index` (counting from 0) of the endlessly extended string,
/// worked out without building the string.
fn letter_at(seed: &[char], mut index: u64) -> char {
    let seed_length = seed.len() as u64;
    // Every letter past the seed is a copy of an earlier letter. Follow the
    // copies backwards until we land inside the seed.
    while index >= seed_length {
        // How many letters were added before this one.
        let added_before = index - seed_length;
        // Steps 1, 2, 3, ... add 1, 2, 3, ... letters, so after n steps the
        // string has gained 1 + 2 + ... + n = n * (n + 1) / 2 letters. Turn
        // that around to count the steps that finished before our letter.
        let finished_steps = ((8 * added_before + 1).isqrt() - 1) / 2;
        let added_by_finished_steps = finished_steps * (finished_steps + 1) / 2;
        // Our letter was written by the next step, this far into its copy.
        let step = finished_steps + 1;
        let place_in_copy = added_before - added_by_finished_steps;
        // That step copied indexes step - 1 up to 2 * step - 2, last one first.
        index = 2 * step - 2 - place_in_copy;
    }
    // The loop ended, so index is inside the seed and fits in usize.
    seed[index as usize]
}

// Read the value after the label on one line, such as "abcde" from "Seed: abcde".
fn value_after<'a>(line: Option<&'a str>, label: &str) -> Result<&'a str, Box<dyn Error>> {
    let line = line.ok_or_else(|| format!("Missing line: {label}"))?;
    let value = line
        .strip_prefix(label)
        .ok_or_else(|| format!("Expected a line starting with {label}: {line}"))?;
    Ok(value.trim())
}

// Turn the three labelled lines into the seed and the two numbers.
fn parse(text: &str) -> Result<Data, Box<dyn Error>> {
    let mut lines = text.lines();
    let seed = value_after(lines.next(), "Seed:")?.to_string();
    let password_start = value_after(lines.next(), "Password start:")?.parse()?;
    let password_length = value_after(lines.next(), "Password length:")?.parse()?;
    Ok(Parameters {
        seed,
        password_start,
        password_length,
    })
}

// Extend the seed until it contains the password, then read the password.
fn part1(parameters: &Data) -> Answer {
    // Index of the password's first letter, and the index just past its last.
    // Part 1's numbers are small, so they fit in usize on any machine.
    let first = (parameters.password_start - 1) as usize;
    let end = first + parameters.password_length as usize;

    let letters = extend_to_length(&parameters.seed, end);
    letters[first..end].iter().collect()
}

// Read the password that starts 100 trillion letters further along.
fn part2(parameters: &Data) -> Answer {
    let seed: Vec<char> = parameters.seed.chars().collect();
    let first = parameters.password_start - 1 + FORGOTTEN_OFFSET;
    let end = first + parameters.password_length;
    (first..end).map(|index| letter_at(&seed, index)).collect()
}

fn main() -> Result<(), Box<dyn Error>> {
    aoc_2026::run("data/day08.txt", parse, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn parse_sample() -> Result<(), Box<dyn Error>> {
        let expected = Parameters {
            seed: String::from("abcde"),
            password_start: 60,
            password_length: 8,
        };
        assert_eq!(parse(SAMPLE)?, expected);
        Ok(())
    }

    // The string after step 11 of the puzzle's walkthrough.
    const AFTER_STEP_11: &str =
        "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc";

    #[test]
    fn extend_step_by_step() {
        // The string after steps 1 to 6 and step 11 of the puzzle's walkthrough.
        let examples = [
            "abcdea",
            "abcdeacb",
            "abcdeacbedc",
            "abcdeacbedccaed",
            "abcdeacbedccaedebcae",
            "abcdeacbedccaedebcaecdebca",
            AFTER_STEP_11,
        ];
        for expected in examples {
            let letters = extend_to_length("abcde", expected.len());
            assert_eq!(String::from_iter(letters), expected);
        }
    }

    #[test]
    fn letter_at_matches_walkthrough() {
        // Looking each letter up directly must agree with the built string.
        let seed: Vec<char> = "abcde".chars().collect();
        for (index, expected) in AFTER_STEP_11.chars().enumerate() {
            assert_eq!(letter_at(&seed, index as u64), expected, "index {index}");
        }
    }

    #[test]
    fn part1_sample() -> Result<(), Box<dyn Error>> {
        let data = parse(SAMPLE)?;
        let answer = part1(&data);
        assert_eq!(answer, "dceacbed");
        Ok(())
    }

    #[test]
    fn part2_sample() -> Result<(), Box<dyn Error>> {
        let data = parse(SAMPLE)?;
        let answer = part2(&data);
        assert_eq!(answer, "edebcaac");
        Ok(())
    }
}
