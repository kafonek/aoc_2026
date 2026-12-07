//! Day 1: count how often container IDs appear.
//! https://adventofcode.com/2026/day/1
//!
//! The core challenge of this problem is aggregation: group equal items, count
//! each group, then rank the groups by count to pick the top or bottom few.

use counter::Counter;
use std::{cmp::Reverse, error::Error};

// Each day's problem has three general steps:
// read(path) -> text
// parse(text) -> Data type
// solve(Data type) -> Answer type
type Data = Vec<u32>;
type Answer = u128;

// Turn file text into a vector of integer IDs.
fn parse(text: &str) -> Result<Data, Box<dyn Error>> {
    let ids = text
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    Ok(ids)
}

// Multiply the three most common IDs.
fn part1(ids: &Data) -> Answer {
    // Count the IDs, then make (ID, count) pairs to sort by frequency.
    let counts: Counter<u32> = ids.iter().copied().collect();
    let mut counts: Vec<(u32, usize)> = counts.into_map().into_iter().collect();
    // Most frequent first; smaller ID first if counts tie.
    counts.sort_by_key(|&(id, count)| (Reverse(count), id));
    let mut product = 1_u128;
    for &(id, _) in counts.iter().take(3) {
        product *= u128::from(id);
    }
    product
}

// Multiply the three least common IDs.
fn part2(ids: &Data) -> Answer {
    // Count the IDs, then make (ID, count) pairs to sort by frequency.
    let counts: Counter<u32> = ids.iter().copied().collect();
    let mut counts: Vec<(u32, usize)> = counts.into_map().into_iter().collect();
    // Least frequent first; smaller ID first if counts tie.
    counts.sort_by_key(|&(id, count)| (count, id));
    let mut product = 1_u128;
    for &(id, _) in counts.iter().take(3) {
        product *= u128::from(id);
    }
    product
}

fn main() -> Result<(), Box<dyn Error>> {
    aoc_2026::run("data/day01.txt", parse, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_sample() -> Result<(), Box<dyn Error>> {
        let input = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";
        let data = parse(input)?;
        let answer = part1(&data);
        assert_eq!(answer, 186276);
        Ok(())
    }

    #[test]
    fn part2_sample() -> Result<(), Box<dyn Error>> {
        let input = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";
        let data = parse(input)?;
        let answer = part2(&data);
        assert_eq!(answer, 193050);
        Ok(())
    }
}
