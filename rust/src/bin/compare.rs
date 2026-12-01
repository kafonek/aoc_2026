//! Entry point for just run/bench; main.rs remains a scratchpad for iteration.

use std::{env, error::Error};

use aoc_2026::{day01, run};

fn main() -> Result<(), Box<dyn Error>> {
    let day = env::var("AOC_DAY").unwrap_or_else(|_| "day01".into());
    match day.as_str() {
        "day01" => run(
            "data/samples/day01.txt",
            day01::parse,
            day01::part1,
            day01::part2,
        ),
        _ => Err(format!("unknown day: {day}").into()),
    }
}
