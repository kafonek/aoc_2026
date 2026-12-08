//! Day 1: count how often container IDs appear.
//! https://adventofcode.com/2026/day/1
//!
//! The core challenge of this problem is aggregation: group equal items, count
//! each group, then rank the groups by count to pick the top or bottom few.
//! A collection that remembers how many times each item appears is called a
//! multiset, or bag; Counter is one.
//! https://en.wikipedia.org/wiki/Multiset
//!
//! Cost: counting is one pass over the IDs. Sorting is the slower step, but it
//! only sorts each distinct ID once, however often that ID appears.

use counter::Counter;
use std::{cmp::Reverse, error::Error};

// Each day's problem has three general steps:
// read(path) -> text
// parse(text) -> Data type
// solve(Data type) -> Answer type
type Data = Vec<u32>;
type Answer = u128;

/// Count the IDs and return (ID, count) pairs, ready to sort by frequency.
fn id_counts(ids: &Data) -> Vec<(u32, usize)> {
    let counts: Counter<u32> = ids.iter().copied().collect();
    counts.into_map().into_iter().collect()
}

/// Multiply the IDs of the first three (ID, count) pairs.
fn product_of_first_three(ranked: &[(u32, usize)]) -> Answer {
    // Three u32 IDs multiplied together can need 96 bits, more than u64 holds.
    let mut product = 1_u128;
    for &(id, _) in ranked.iter().take(3) {
        product *= u128::from(id);
    }
    product
}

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
    let mut counts = id_counts(ids);
    // Most frequent first; smaller ID first if counts tie.
    counts.sort_by_key(|&(id, count)| (Reverse(count), id));
    product_of_first_three(&counts)
}

// Multiply the three least common IDs.
fn part2(ids: &Data) -> Answer {
    let mut counts = id_counts(ids);
    // Least frequent first; smaller ID first if counts tie.
    counts.sort_by_key(|&(id, count)| (count, id));
    product_of_first_three(&counts)
}

fn main() -> Result<(), Box<dyn Error>> {
    aoc_2026::run("data/day01.txt", parse, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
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

    #[test]
    fn part1_sample() -> Result<(), Box<dyn Error>> {
        let data = parse(SAMPLE)?;
        let answer = part1(&data);
        assert_eq!(answer, 186276);
        Ok(())
    }

    #[test]
    fn part2_sample() -> Result<(), Box<dyn Error>> {
        let data = parse(SAMPLE)?;
        let answer = part2(&data);
        assert_eq!(answer, 193050);
        Ok(())
    }
}
