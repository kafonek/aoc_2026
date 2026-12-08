//! Day 5: find every number a fancy microwave can display in a few button presses.
//! https://adventofcode.com/2026/day/5
//!
//! Think of this one as exploring a map of states: every screen value is a
//! place, and every button is a road to another value. Breadth-first search
//! visits everything one press away, then two, and so on. Part 1 stops after
//! three rounds; part 2 keeps going until nothing new turns up.
//! https://en.wikipedia.org/wiki/Breadth-first_search
//!
//! Cost: each value is pressed onward only once, so the work is the number of
//! reachable values times the number of buttons. Part 2's four-digit screen
//! caps that at 10,000 values.

use std::{collections::HashSet, error::Error};

// Each day's problem has three general steps:
// read(path) -> text
// parse(text) -> Data type
// solve(Data type) -> Answer type
type Data = Vec<Button>;
type Answer = u128;

// The number on the screen. Assumption: a few presses of small buttons (part 1),
// or one press on a four-digit value (part 2), stay far below u64::MAX
// (about 1.8 * 10^19), so the arithmetic cannot overflow.
type Display = u64;

// Part 2's screen shows at most four digits.
const MAX_SCREEN_VALUE: Display = 9999;

// One microwave button. Each variant carries only the numbers that button needs.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Button {
    Append(Display),   // [A]    write A after the current digits
    Multiply(Display), // [*A]   multiply by A
    Divide(Display),   // [/A]   divide by A, rounding down
    // [A->B] replace every A in the digits with B. Kept as text because the
    // replacement works on the digits as written, not on the number's value.
    Replace { old: String, new: String },
    Octal,     // [oct]  rewrite the value in base 8, then read those digits as decimal
    Backspace, // [bksp] remove the rightmost digit
}

/// Read a run of digits back as a number; leading zeros are fine ("03" is 3).
fn read_digits(digits: &str) -> Display {
    // Invariant: callers only pass decimal digits, so this can fail only if the
    // number is too big for Display, which the assumption above rules out.
    digits
        .parse()
        .expect("screen digits should fit in the Display type")
}

/// What the screen shows after pressing one button.
/// With a `max_value`, a press that would go past it does nothing.
fn press(button: &Button, value: Display, max_value: Option<Display>) -> Display {
    // match must handle every variant, so a new button kind cannot be forgotten.
    let pressed = match button {
        // Writing 3 after 0 gives "03", which reads back as 3: the puzzle's
        // "a displayed 0 is replaced" rule needs no special case.
        Button::Append(number) => read_digits(&format!("{value}{number}")),
        Button::Multiply(factor) => value * factor,
        Button::Divide(divisor) => value / divisor, // Integer division rounds down.
        Button::Replace { old, new } => read_digits(&value.to_string().replace(old, new)),
        Button::Octal => read_digits(&format!("{value:o}")), // {:o} formats in base 8.
        Button::Backspace => value / 10,                     // A single digit becomes 0.
    };
    if let Some(limit) = max_value
        && pressed > limit
    {
        return value; // Too big for the screen: the button has no effect.
    }
    pressed
}

/// Every value the screen can show, starting from 0.
/// `max_presses` of None means any number of presses; `max_value` of None means
/// the screen has no size limit.
fn reachable_values(
    buttons: &[Button],
    max_presses: Option<usize>,
    max_value: Option<Display>,
) -> HashSet<Display> {
    let mut reachable = HashSet::from([0]);
    // The values first reached by the previous round of presses.
    let mut newest = vec![0];
    let mut rounds = 0;
    // Stop when a round finds nothing new, or when the presses run out.
    while !newest.is_empty() && max_presses != Some(rounds) {
        rounds += 1;
        let mut found = Vec::new();
        for &value in &newest {
            for button in buttons {
                let next = press(button, value, max_value);
                // insert returns true only the first time a value is added.
                // Values seen before were already pressed onward in an earlier round.
                if reachable.insert(next) {
                    found.push(next);
                }
            }
        }
        newest = found;
    }
    reachable
}

// Turn one label such as "*9" or "1->9" (brackets already removed) into a Button.
fn parse_button(label: &str) -> Result<Button, Box<dyn Error>> {
    if label == "oct" {
        return Ok(Button::Octal);
    }
    if label == "bksp" {
        return Ok(Button::Backspace);
    }
    // strip_prefix returns Some(rest) when the label starts with that character.
    if let Some(number) = label.strip_prefix('*') {
        return Ok(Button::Multiply(number.parse()?));
    }
    if let Some(number) = label.strip_prefix('/') {
        let divisor: Display = number.parse()?;
        if divisor == 0 {
            return Err("A divide button cannot divide by zero".into());
        }
        return Ok(Button::Divide(divisor));
    }
    if let Some((old, new)) = label.split_once("->") {
        // Parse both sides only to check that they are numbers.
        old.parse::<Display>()?;
        new.parse::<Display>()?;
        return Ok(Button::Replace {
            old: old.to_string(),
            new: new.to_string(),
        });
    }
    Ok(Button::Append(label.parse()?))
}

// Turn file text into buttons: labels in square brackets, separated by spaces.
fn parse(text: &str) -> Result<Data, Box<dyn Error>> {
    let mut data = Vec::new();
    for token in text.split_whitespace() {
        // Each strip returns an Option; ok_or_else turns "no brackets" into an error.
        let label = token
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
            .ok_or_else(|| format!("Expected a button in brackets: {token}"))?;
        data.push(parse_button(label)?);
    }
    Ok(data)
}

// Sum every distinct value reachable in at most three presses.
fn part1(buttons: &Data) -> Answer {
    let mut total = 0;
    for value in reachable_values(buttons, Some(3), None) {
        total += u128::from(value);
    }
    total
}

// Sum every distinct value reachable in any number of presses on a four-digit screen.
fn part2(buttons: &Data) -> Answer {
    let mut total = 0;
    for value in reachable_values(buttons, None, Some(MAX_SCREEN_VALUE)) {
        total += u128::from(value);
    }
    total
}

fn main() -> Result<(), Box<dyn Error>> {
    aoc_2026::run("data/day05.txt", parse, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_sample() -> Result<(), Box<dyn Error>> {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let data = parse(input)?;
        let answer = part1(&data);
        assert_eq!(answer, 4268);
        Ok(())
    }

    #[test]
    fn part1_button_examples() -> Result<(), Box<dyn Error>> {
        // (button, value before, value after), from the puzzle's button descriptions.
        for (label, before, after) in [
            ("3", 0, 3),
            ("3", 3, 33),
            ("*11", 0, 0),
            ("*11", 123, 1353),
            ("/7", 118, 16),
            ("/7", 16, 2),
            ("1->8", 101, 808),
            ("0->8", 0, 8),
            ("oct", 123, 173),
            ("oct", 173, 255),
            ("bksp", 26, 2),
            ("bksp", 2, 0),
            ("bksp", 0, 0),
        ] {
            let button = parse_button(label)?;
            assert_eq!(press(&button, before, None), after, "[{label}] on {before}");
        }
        Ok(())
    }

    #[test]
    fn part2_sample() -> Result<(), Box<dyn Error>> {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let data = parse(input)?;
        let answer = part2(&data);
        assert_eq!(answer, 35332647);
        Ok(())
    }

    #[test]
    fn part2_screen_limit_examples() -> Result<(), Box<dyn Error>> {
        // A press that would need more than four digits leaves the value alone.
        for (label, before, after) in [("*2", 4096, 8192), ("*2", 8192, 8192)] {
            let button = parse_button(label)?;
            let pressed = press(&button, before, Some(MAX_SCREEN_VALUE));
            assert_eq!(pressed, after, "[{label}] on {before}");
        }
        Ok(())
    }
}
