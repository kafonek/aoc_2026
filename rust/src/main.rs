use std::{error::Error, path::Path};

use aoc_2026::read_file;

// Select the day here, then edit its module while iterating.
use aoc_2026::day01 as day;
const DAY: &str = "day01";

fn main() -> Result<(), Box<dyn Error>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../data/samples/{DAY}.txt"));
    let bytes = read_file(&path)?;
    let parsed = day::parse(&bytes)?;
    let solution = day::part1(&parsed)?;
    println!("{solution}");
    Ok(())
}
