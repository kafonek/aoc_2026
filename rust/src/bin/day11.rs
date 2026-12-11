//! Day 11: run the warehouse's one-register logistics program.
//! https://adventofcode.com/2026/day/11
//!
//! Part 1 is a small interpreter: read each instruction and do what it says.
//! Part 2 asks which starting values end on 2026, and there are far too many
//! to find one at a time. A conditional "acc = X - acc" folds the number line
//! like a sheet of paper, laying one stretch of values on top of another, and
//! every fold can double the count. So instead of running the program on one
//! value, we run it on whole stretches of values at once, remembering how
//! many starting values are stacked on each stretch. Analysing a program by
//! running it on sets of values is called abstract interpretation; the
//! bookkeeping for stretches that land on each other is a sweep along the
//! number line.
//! https://en.wikipedia.org/wiki/Interpreter_(computing)
//! https://en.wikipedia.org/wiki/Abstract_interpretation
//! https://en.wikipedia.org/wiki/Sweep_line_algorithm
//!
//! Cost: part 1 is one pass over the instructions. In part 2 each instruction
//! adds at most a couple of new cuts between stretches, so there are never more
//! than a few hundred of them, even though they stand for trillions of values.

use std::{collections::BTreeMap, error::Error};

// Each day's problem has three general steps:
// read(path) -> text
// parse(text) -> Data type
// solve(Data type) -> Answer type
type Data = Vec<Instruction>;
// Signed: "X - acc" can go below zero. Our input's numbers reach about a
// hundred trillion and there are 160 instructions, so totals stay far inside
// what i64 holds (about nine million trillion).
type Answer = i64;

// Part 1: the item number of the official hard copy of pi.
const PI_ITEM: i64 = 2026;

// What an instruction does to the accumulator.
#[derive(Debug, PartialEq)]
enum Operation {
    Add(i64),          // acc = acc + X
    SubtractFrom(i64), // acc = X - acc
}

// When an instruction runs.
#[derive(Debug, PartialEq)]
enum Condition {
    Always,
    LessThan(i64),    // ... if acc < Y
    GreaterThan(i64), // ... if acc > Y
}

#[derive(Debug, PartialEq)]
struct Instruction {
    operation: Operation,
    condition: Condition,
}

/// Does an instruction with this condition run when the accumulator holds `acc`?
fn runs(condition: &Condition, acc: i64) -> bool {
    match *condition {
        Condition::Always => true,
        Condition::LessThan(limit) => acc < limit,
        Condition::GreaterThan(limit) => acc > limit,
    }
}

/// Run the whole program on a starting accumulator value.
fn run_program(program: &[Instruction], start: i64) -> i64 {
    let mut acc = start;
    for instruction in program {
        if runs(&instruction.condition, acc) {
            acc = match instruction.operation {
                Operation::Add(amount) => acc + amount,
                Operation::SubtractFrom(amount) => amount - acc,
            };
        }
    }
    acc
}

// Turn each line into an instruction.
fn parse(text: &str) -> Result<Data, Box<dyn Error>> {
    let mut program = Vec::new();
    for line in text.lines() {
        // Split off the optional condition, then match the words of each half.
        let (action, condition) = match line.split_once(" if ") {
            Some((action, condition)) => (action, Some(condition)),
            None => (line, None),
        };
        let words: Vec<&str> = action.split_whitespace().collect();
        let operation = match words.as_slice() {
            ["acc", "=", "acc", "+", amount] => Operation::Add(amount.parse()?),
            ["acc", "=", amount, "-", "acc"] => Operation::SubtractFrom(amount.parse()?),
            _ => return Err(format!("Unrecognized instruction: {line}").into()),
        };
        let condition = match condition {
            None => Condition::Always,
            Some(condition) => {
                let words: Vec<&str> = condition.split_whitespace().collect();
                match words.as_slice() {
                    ["acc", "<", limit] => Condition::LessThan(limit.parse()?),
                    ["acc", ">", limit] => Condition::GreaterThan(limit.parse()?),
                    _ => return Err(format!("Unrecognized condition: {line}").into()),
                }
            }
        };
        program.push(Instruction {
            operation,
            condition,
        });
    }
    Ok(program)
}

// Find the location ID the program reports for the hard copy of pi.
fn part1(program: &Data) -> Answer {
    run_program(program, PI_ITEM)
}

// A run of neighboring accumulator values, low to high inclusive, that
// each have the same number of starting values sitting on them.
#[derive(Debug, Clone, Copy)]
struct Span {
    low: i64,
    high: i64,
    // Never more than the number of starting values we consider, which fits
    // in i64 for the same reason the accumulator does.
    starts: i64,
}

/// The part of a span from `low` to `high`, or None if that is empty.
fn part_of(span: Span, low: i64, high: i64) -> Option<Span> {
    // then_some turns true into Some(value) and false into None.
    (low <= high).then_some(Span {
        low,
        high,
        starts: span.starts,
    })
}

/// Turn spans that may overlap into spans that do not, in order, adding up
/// the starting values wherever spans overlap.
fn merged(spans: &[Span]) -> Vec<Span> {
    // Note how the count changes along the number line: up where a span
    // begins, back down just past where it ends. BTreeMap is a map that
    // keeps its keys in order, so we can walk those places left to right.
    let mut changes: BTreeMap<i64, i64> = BTreeMap::new();
    for span in spans {
        *changes.entry(span.low).or_default() += span.starts;
        *changes.entry(span.high + 1).or_default() -= span.starts;
    }
    // Walk the places in order, keeping a running count between them.
    let mut result = Vec::new();
    let mut starts = 0;
    let mut low = 0;
    for (&place, &change) in &changes {
        if starts > 0 {
            result.push(Span {
                low,
                high: place - 1,
                starts,
            });
        }
        starts += change;
        low = place;
    }
    result
}

/// Run one instruction on every span at once.
fn run_on_spans(spans: &[Span], instruction: &Instruction) -> Vec<Span> {
    let mut pieces = Vec::new();
    for &span in spans {
        // Cut the span where the condition changes: one part runs the
        // instruction and the other part stays as it is.
        let (running, staying) = match instruction.condition {
            Condition::Always => (Some(span), None),
            Condition::LessThan(limit) => (
                part_of(span, span.low, span.high.min(limit - 1)),
                part_of(span, span.low.max(limit), span.high),
            ),
            Condition::GreaterThan(limit) => (
                part_of(span, span.low.max(limit + 1), span.high),
                part_of(span, span.low, span.high.min(limit)),
            ),
        };
        pieces.extend(staying);
        if let Some(running) = running {
            let (low, high) = match instruction.operation {
                // Adding slides the whole span along.
                Operation::Add(amount) => (running.low + amount, running.high + amount),
                // Subtracting from a number flips the span end for end.
                Operation::SubtractFrom(amount) => (amount - running.high, amount - running.low),
            };
            pieces.push(Span {
                low,
                high,
                starts: running.starts,
            });
        }
    }
    // The part that moved can land on top of a part that stayed.
    merged(&pieces)
}

/// How many starting accumulator values make the program end on `result`.
fn count_starts_that_end_on(program: &[Instruction], result: i64) -> i64 {
    // An instruction moves the accumulator toward or away from zero by at
    // most its number, so a start further from zero than this can never
    // come back to `result`. That lets us begin with a span that has ends.
    let mut reach = result.abs();
    for instruction in program {
        reach += match instruction.operation {
            Operation::Add(amount) | Operation::SubtractFrom(amount) => amount.abs(),
        };
    }

    // To begin with, every value has exactly one start sitting on it: itself.
    let mut spans = vec![Span {
        low: -reach,
        high: reach,
        starts: 1,
    }];
    for instruction in program {
        spans = run_on_spans(&spans, instruction);
    }
    eprintln!(
        "spans {} max {:?}",
        spans.len(),
        spans.iter().map(|s| s.starts).max()
    );
    for span in spans {
        if span.low <= result && result <= span.high {
            return span.starts;
        }
    }
    0
}

// Count the location IDs for which the program reports the hard copy of pi.
fn part2(program: &Data) -> Answer {
    count_starts_that_end_on(program, PI_ITEM)
}

fn main() -> Result<(), Box<dyn Error>> {
    aoc_2026::run("data/day11.txt", parse, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    #[test]
    fn single_instructions() -> Result<(), Box<dyn Error>> {
        // The puzzle's one-line examples: (instruction, accumulator before, after).
        let examples = [
            ("acc = acc + -3", 11, 8),
            ("acc = 93 - acc", 8, 85),
            ("acc = acc + 10 if acc < 100", 90, 100),
            ("acc = acc + 10 if acc < 100", 100, 100),
        ];
        for (line, before, after) in examples {
            let program = parse(line)?;
            assert_eq!(run_program(&program, before), after, "{line}");
        }
        Ok(())
    }

    #[test]
    fn part1_sample() -> Result<(), Box<dyn Error>> {
        let data = parse(SAMPLE)?;
        let answer = part1(&data);
        assert_eq!(answer, 3545);
        Ok(())
    }

    #[test]
    fn listed_locations_produce_the_item() -> Result<(), Box<dyn Error>> {
        // The puzzle lists the 40 location IDs that produce item 2026.
        let data = parse(SAMPLE)?;
        let locations = [
            412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450,
            455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495,
            496, 497, 498, 503, 504, 507,
        ];
        for location in locations {
            assert_eq!(run_program(&data, location), 2026, "location {location}");
        }
        Ok(())
    }

    #[test]
    fn part2_sample() -> Result<(), Box<dyn Error>> {
        let data = parse(SAMPLE)?;
        let answer = part2(&data);
        assert_eq!(answer, 40);
        Ok(())
    }
}
