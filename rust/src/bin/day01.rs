//! Day 1: multiply the three most and least frequent container IDs.
//! https://adventofcode.com/2026/day/1

use counter::Counter;
use std::{cmp::Reverse, error::Error};

// Each day's problem has three general steps:
// read(path) -> bytes
// parse(bytes) -> Data type
// solve(Data type) -> Answer type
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
    aoc_2026::run("data/samples/day01.txt", parse, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use aoc_2026::read_file;
    use std::path::Path;

    #[test]
    fn part1_sample() -> Result<(), Box<dyn Error>> {
        let input_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/samples/day01.txt");
        let bytes = read_file(&input_path)?;
        let data = parse(&bytes)?;
        let answer = part1(&data);
        assert_eq!(answer, 186276);
        Ok(())
    }

    #[test]
    fn part2_sample() -> Result<(), Box<dyn Error>> {
        let input_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/samples/day01.txt");
        let bytes = read_file(&input_path)?;
        let data = parse(&bytes)?;
        let answer = part2(&data);
        assert_eq!(answer, 193050);
        Ok(())
    }
}
