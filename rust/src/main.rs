use std::{env, error::Error};

// Select the day here, then update day_name below.
mod day01;
use day01 as day;

fn main() -> Result<(), Box<dyn Error>> {
    let day_name = stringify!(day01);
    // The just recipes set AOC_DAY so we don't compare different puzzles by mistake.
    match env::var("AOC_DAY") {
        Ok(requested) if requested != day_name => {
            return Err(
                format!("main.rs selects {day_name}; switch it to {requested} first").into(),
            );
        }
        _ => {}
    }

    aoc_2026::run(
        &format!("data/samples/{day_name}.txt"),
        day::parse,
        day::part1,
        day::part2,
    )
}
