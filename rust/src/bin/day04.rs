//! Day 4: find the shortest repeating instructions that reprint damaged barcodes.
//! https://adventofcode.com/2026/day/4
//!
//! This problem is about finding the smallest repeating pattern (the period) of
//! a string, with the twist that some letters are unknown. Strings with holes
//! like that are called partial words; a length works when every known letter
//! agrees with the known letters one, two, three... repeats further along.
//! https://en.wikipedia.org/wiki/Partial_word
//!
//! Cost: we try each length in turn and each try reads the whole barcode, so a
//! barcode twice as long can take about four times the work.

use std::error::Error;
use strum::EnumString;

// Each day's problem has three general steps:
// read(path) -> text
// parse(text) -> Data type
// solve(Data type) -> Answer type
type Data = Vec<Barcode>;
type Answer = u128;

// One barcode, left to right. None marks a stripe that is too damaged to read (?).
type Barcode = Vec<Option<Color>>;

// strum's EnumString derive turns "r" into Color::Red when parsing.
#[derive(Clone, Copy, PartialEq, Eq, EnumString)]
enum Color {
    #[strum(serialize = "r")]
    Red,
    #[strum(serialize = "o")]
    Orange,
    #[strum(serialize = "y")]
    Yellow,
    #[strum(serialize = "g")]
    Green,
    #[strum(serialize = "b")]
    Blue,
    #[strum(serialize = "v")]
    Violet,
}

/// Could the printer produce this barcode by repeating `length` instructions?
/// Stripe 0 uses instruction 0, stripe 1 uses instruction 1, and so on, wrapping
/// back to instruction 0 after the last one. So every readable stripe that lands
/// on the same instruction must be the same color. Damaged stripes match anything.
fn repeats_with_length(barcode: &[Option<Color>], length: usize) -> bool {
    // The color each instruction must print; None until a readable stripe decides it.
    let mut instructions: Vec<Option<Color>> = vec![None; length];
    for (position, &stripe) in barcode.iter().enumerate() {
        let Some(color) = stripe else {
            continue; // A damaged stripe can be any color.
        };
        let instruction = &mut instructions[position % length];
        match *instruction {
            None => *instruction = Some(color),
            Some(decided) if decided != color => return false,
            Some(_) => {}
        }
    }
    true
}

/// Try instruction lists from shortest to longest and keep the first that works.
fn fewest_instructions(barcode: &[Option<Color>]) -> usize {
    for length in 1..barcode.len() {
        if repeats_with_length(barcode, length) {
            return length;
        }
    }
    // One instruction per stripe always works, because nothing repeats.
    barcode.len()
}

// Turn file text into barcodes: one per line, one color or ? per letter.
fn parse(text: &str) -> Result<Data, Box<dyn Error>> {
    let mut data = Vec::new();
    for line in text.lines() {
        let mut barcode = Vec::new();
        for letter in line.chars() {
            if letter == '?' {
                barcode.push(None);
            } else {
                // parse() works on text, so the letter becomes a one-letter String first.
                barcode.push(Some(letter.to_string().parse::<Color>()?));
            }
        }
        data.push(barcode);
    }
    Ok(data)
}

// Total the fewest instructions needed to reprint every barcode.
fn part1(barcodes: &Data) -> Answer {
    let mut total = 0;
    for barcode in barcodes {
        // usize to u128 never loses information, so `as` is safe here.
        total += fewest_instructions(barcode) as u128;
    }
    total
}

// Join every line into one long barcode and find its fewest instructions.
fn part2(barcodes: &Data) -> Answer {
    // flatten() walks the stripes of each barcode in turn, which is the same
    // as removing the newlines. Stripes are small Copy values, so copied() is cheap.
    let long_barcode: Barcode = barcodes.iter().flatten().copied().collect();
    fewest_instructions(&long_barcode) as u128
}

fn main() -> Result<(), Box<dyn Error>> {
    aoc_2026::run("data/day04.txt", parse, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_sample() -> Result<(), Box<dyn Error>> {
        let input = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        let data = parse(input)?;
        let answer = part1(&data);
        assert_eq!(answer, 16);
        Ok(())
    }

    #[test]
    fn part1_each_barcode() -> Result<(), Box<dyn Error>> {
        for (barcode, expected) in [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ] {
            let data = parse(barcode)?;
            let answer = part1(&data);
            assert_eq!(answer, expected, "barcode: {barcode}");
        }
        Ok(())
    }

    #[test]
    fn part2_sample() -> Result<(), Box<dyn Error>> {
        let input = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        let data = parse(input)?;
        let answer = part2(&data);
        assert_eq!(answer, 16);
        Ok(())
    }
}
