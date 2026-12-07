//! Day 7: follow chained location instructions to find the backup shovel.
//! https://adventofcode.com/2026/day/7
//!
//! Underneath, this is a system of linear equations. Every instruction is a
//! small equation linking locations ("Y is -2,+8 from X" says Y - X = -2,+8),
//! and many of them link locations we do not know yet. We solve them the way
//! school algebra does, by substitution: use each equation to write one
//! location in terms of the others, and swap that in everywhere else, until
//! the location we want has nothing unknown left in it.
//! https://en.wikipedia.org/wiki/System_of_linear_equations

use aoc_2026::grid::{Point, Vector};
use num_rational::Ratio;
use std::{
    collections::{BTreeMap, HashMap},
    error::Error,
};

// Each day's problem has three general steps:
// read(path) -> text
// parse(text) -> Data type
// solve(Data type) -> Answer type
//
// Data keeps the instructions as a list rather than a map by name: a location
// can be described on several lines, and some are only ever mentioned inside
// another location's instruction.
type Data = Vec<Instruction>;
// The answer is a coordinate pair such as "10185,13797", so it is text.
type Answer = String;

// One line of the input. Each variant carries only what it needs.
#[derive(Debug, Clone)]
enum Instruction {
    // "X is at 123,456": the coordinates are given directly.
    At {
        name: String,
        point: Point,
    },
    // "Y is -2,+8 from X": start at another location and take one step.
    Offset {
        name: String,
        step: Vector,
        start: String,
    },
    // "Z is between X and Y": exactly halfway between two other locations.
    Between {
        name: String,
        first: String,
        second: String,
    },
}

// An exact fraction, like Python's Fraction. Halving and dividing while we
// solve can leave halves and quarters along the way, and floating point would
// round them. Assumption: the numbers stay far inside i128's range.
type Number = Ratio<i128>;

fn whole(number: i64) -> Number {
    Ratio::from_integer(i128::from(number))
}

// A position written as a fixed part plus multiples of locations we have not
// pinned down yet. For example "10,20 + 1/2 of B" has x = 10, y = 20 and
// terms = {B: 1/2}. With no terms left, it is simply a known position.
//
// The names are borrowed from the instructions (that is what 'a says), so no
// text is copied. A BTreeMap keeps the names in alphabetical order, which
// makes every run pick the same location to solve for.
#[derive(Debug, Clone)]
struct Formula<'a> {
    x: Number,
    y: Number,
    terms: BTreeMap<&'a str, Number>,
}

fn empty_formula<'a>() -> Formula<'a> {
    Formula {
        x: whole(0),
        y: whole(0),
        terms: BTreeMap::new(),
    }
}

/// Add `multiple` of the location `name` to the formula.
fn add_term<'a>(formula: &mut Formula<'a>, name: &'a str, multiple: Number) {
    let total = formula.terms.get(name).copied().unwrap_or(whole(0)) + multiple;
    if total == whole(0) {
        // The location cancelled out, so the formula no longer mentions it.
        formula.terms.remove(name);
    } else {
        formula.terms.insert(name, total);
    }
}

/// Add `multiple` copies of a whole other formula to the formula.
fn add_formula<'a>(formula: &mut Formula<'a>, multiple: Number, other: &Formula<'a>) {
    formula.x += multiple * other.x;
    formula.y += multiple * other.y;
    for (&name, &amount) in &other.terms {
        add_term(formula, name, multiple * amount);
    }
}

/// If the formula mentions `name`, swap in what that location equals.
fn substitute<'a>(formula: &mut Formula<'a>, name: &str, replacement: &Formula<'a>) {
    if let Some(multiple) = formula.terms.remove(name) {
        add_formula(formula, multiple, replacement);
    }
}

/// Rewrite an instruction as a formula that must come to zero.
fn as_equation(instruction: &Instruction) -> Formula<'_> {
    let mut equation = empty_formula();
    match instruction {
        // "X is at 5,7" means X - 5,7 = 0.
        Instruction::At { name, point } => {
            add_term(&mut equation, name, whole(1));
            equation.x -= whole(point.x);
            equation.y -= whole(point.y);
        }
        // "Y is -2,+8 from X" means Y - X - (-2,+8) = 0.
        Instruction::Offset { name, step, start } => {
            add_term(&mut equation, name, whole(1));
            add_term(&mut equation, start, whole(-1));
            equation.x -= whole(step.dx);
            equation.y -= whole(step.dy);
        }
        // "Z is between X and Y" means Z = (X + Y) / 2, or 2Z - X - Y = 0.
        Instruction::Between {
            name,
            first,
            second,
        } => {
            add_term(&mut equation, name, whole(2));
            add_term(&mut equation, first, whole(-1));
            add_term(&mut equation, second, whole(-1));
        }
    }
    equation
}

/// Work out where `target` is by solving all the instructions together.
/// Returns None when they do not pin the target down to whole coordinates.
fn locate(instructions: &Data, target: &str) -> Option<Point> {
    // What each solved location equals. These formulas only ever mention
    // locations that are not solved yet.
    let mut solved: HashMap<&str, Formula> = HashMap::new();

    for instruction in instructions {
        let mut equation = as_equation(instruction);

        // Swap in everything we already know about the locations it mentions.
        let mentioned: Vec<&str> = equation.terms.keys().copied().collect();
        for name in mentioned {
            if let Some(formula) = solved.get(name) {
                substitute(&mut equation, name, formula);
            }
        }

        // Pick a location the equation still mentions and solve for it.
        // If none is left, the instruction only repeats what we already know.
        let Some((&name, &multiple)) = equation.terms.iter().next() else {
            continue;
        };
        // The equation reads: multiple * name + rest = 0,
        // so name = -rest / multiple.
        equation.terms.remove(name);
        let mut formula = empty_formula();
        add_formula(&mut formula, whole(-1) / multiple, &equation);

        // Swap the newly solved location into the formulas we already have,
        // so they keep mentioning only unsolved locations.
        for other in solved.values_mut() {
            substitute(other, name, &formula);
        }
        solved.insert(name, formula);
    }

    let formula = solved.get(target)?;
    // Terms left over mean the instructions never pinned the target down.
    if !formula.terms.is_empty() || !formula.x.is_integer() || !formula.y.is_integer() {
        return None;
    }
    // try_from fails (and ok()? returns None) if a coordinate is too big for i64.
    Some(Point {
        x: i64::try_from(formula.x.to_integer()).ok()?,
        y: i64::try_from(formula.y.to_integer()).ok()?,
    })
}

// Turn "123,456" or "-2,+8" into two numbers. Rust's integer parser accepts a
// leading + or -, so the signed steps need no special handling.
fn parse_pair(text: &str) -> Result<(i64, i64), Box<dyn Error>> {
    let (x, y) = text
        .split_once(',')
        .ok_or_else(|| format!("Expected two numbers separated by a comma: {text}"))?;
    Ok((x.parse()?, y.parse()?))
}

// Turn file text into instructions, one per line.
fn parse(text: &str) -> Result<Data, Box<dyn Error>> {
    let mut data = Vec::new();
    for line in text.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        // A slice pattern checks the number of words and the fixed words
        // ("is", "at", ...) at once, and names the remaining words.
        let instruction = match words.as_slice() {
            [name, "is", "at", coordinates] => {
                let (x, y) = parse_pair(coordinates)?;
                Instruction::At {
                    name: name.to_string(),
                    point: Point { x, y },
                }
            }
            [name, "is", step, "from", start] => {
                let (dx, dy) = parse_pair(step)?;
                Instruction::Offset {
                    name: name.to_string(),
                    step: Vector { dx, dy },
                    start: start.to_string(),
                }
            }
            [name, "is", "between", first, "and", second] => Instruction::Between {
                name: name.to_string(),
                first: first.to_string(),
                second: second.to_string(),
            },
            _ => return Err(format!("Unrecognized instruction: {line}").into()),
        };
        data.push(instruction);
    }
    Ok(data)
}

// Find the coordinates of the SHOVEL.
fn part1(instructions: &Data) -> Answer {
    // Invariant from the puzzle: following the instructions always leads to
    // the SHOVEL, so it can be placed for valid input.
    let shovel = locate(instructions, "SHOVEL").expect("the instructions should place the SHOVEL");
    format!("{},{}", shovel.x, shovel.y)
}

// Find the coordinates of the X that marks the buried barrel.
fn part2(instructions: &Data) -> Answer {
    // Invariant from the puzzle: the instructions also pin down the X.
    let x_mark = locate(instructions, "X").expect("the instructions should place the X");
    format!("{},{}", x_mark.x, x_mark.y)
}

fn main() -> Result<(), Box<dyn Error>> {
    aoc_2026::run("data/day07.txt", parse, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn part1_sample() -> Result<(), Box<dyn Error>> {
        let data = parse(SAMPLE)?;
        let answer = part1(&data);
        assert_eq!(answer, "10185,13797");
        Ok(())
    }

    #[test]
    fn part1_steps_along_the_way() -> Result<(), Box<dyn Error>> {
        // The locations the puzzle works out on its way to the SHOVEL.
        let data = parse(SAMPLE)?;
        for (name, x, y) in [
            ("B", 10623, 13546),
            ("D", 10501, 13717),
            ("C", 10410, 13777),
        ] {
            assert_eq!(locate(&data, name), Some(Point { x, y }), "{name}");
        }
        Ok(())
    }

    #[test]
    fn part2_instructions_read_backwards() -> Result<(), Box<dyn Error>> {
        // Part 2 has no sample of its own. These reuse the puzzle's X, Y, Z
        // example (X at 123,456; Y at 121,464; Z at 122,460) with X left for
        // us to work out from the locations that are described in terms of it.
        for input in [
            "Y is at 121,464\nY is -2,+8 from X",
            "Y is at 121,464\nZ is at 122,460\nZ is between X and Y",
            "Y is at 121,464\nZ is at 122,460\nZ is between Y and X",
        ] {
            let data = parse(input)?;
            assert_eq!(part2(&data), "123,456", "{input}");
        }
        Ok(())
    }

    #[test]
    fn part2_location_described_twice() -> Result<(), Box<dyn Error>> {
        // The real input describes some locations on several lines. Here the
        // first line about Y is no help, and the second one places it.
        let input = "Y is +1,+1 from W\nY is at 121,464\nY is -2,+8 from X";
        let data = parse(input)?;
        assert_eq!(part2(&data), "123,456");
        Ok(())
    }

    #[test]
    fn part2_instructions_solved_together() -> Result<(), Box<dyn Error>> {
        // Our own example: neither X nor Y can be placed from one line alone.
        // The two lines together say X + Y = 10,10 and Y - X = 2,4, which
        // only X at 4,3 (and Y at 6,7) satisfies.
        let input = "M is at 5,5\nM is between X and Y\nY is +2,+4 from X";
        let data = parse(input)?;
        assert_eq!(part2(&data), "4,3");
        Ok(())
    }
}
