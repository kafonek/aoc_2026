//! Day 1: multiply the three most and least frequent container IDs.

use std::{cmp::Reverse, collections::HashMap, error::Error};

// Types we parse the input bytes into and the answer we expect to generate.
type Data = Vec<u32>;
type Answer = u128;

// Turn file bytes into a vector of integer IDs.
fn parse(bytes: &[u8]) -> Result<Data, Box<dyn Error>> {
    let text = std::str::from_utf8(bytes)?;
    let ids = text
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    Ok(ids)
}

fn part1(ids: &Data) -> Answer {
    // Count the IDs, then turn the map into a vector of (ID, count) pairs.
    let mut counts = HashMap::new();
    for &id in ids {
        let count = counts.entry(id).or_insert(0_usize);
        *count += 1;
    }

    let mut counts: Vec<(u32, usize)> = counts.into_iter().collect();
    // Most frequent first; smaller ID first if counts tie.
    counts.sort_by_key(|&(id, count)| (Reverse(count), id));
    let mut product = 1_u128;
    for &(id, _) in counts.iter().take(3) {
        product *= u128::from(id);
    }
    product
}

fn part2(ids: &Data) -> Answer {
    // Count the IDs, then turn the map into a vector of (ID, count) pairs.
    let mut counts = HashMap::new();
    for &id in ids {
        let count = counts.entry(id).or_insert(0_usize);
        *count += 1;
    }

    let mut counts: Vec<(u32, usize)> = counts.into_iter().collect();
    // Least frequent first; smaller ID first if counts tie.
    counts.sort_by_key(|&(id, count)| (count, id));
    let mut product = 1_u128;
    for &(id, _) in counts.iter().take(3) {
        product *= u128::from(id);
    }
    product
}

fn main() -> Result<(), Box<dyn Error>> {
    aoc_2026::run("data/samples/day01.txt", parse, part1, part2)
}
