//! Shared pipeline; day files supply plain parsing and solving functions.

use std::{
    error::Error,
    fmt::Display,
    fs,
    path::{Path, PathBuf},
};

pub mod grid;
mod tracing;

pub fn read_file(path: &Path) -> std::io::Result<String> {
    fs::read_to_string(path)
}

/// Read once, parse once, and pass the same data to both parts.
/// Print both answers; with tracing enabled, time reading, parsing, and solving separately.
/// Data is the type returned by the day's parser and borrowed by both parts.
/// Answer is whatever both parts return; it only needs to be printable (Display),
/// so most days use a number and a day with a text answer can use String.
// Keep the parser signature visible here so the full data flow is easy to read.
#[allow(clippy::type_complexity)]
pub fn run<Data, Answer: Display>(
    input_path: &str,
    parse: fn(&str) -> Result<Data, Box<dyn Error>>,
    part1: fn(&Data) -> Answer,
    part2: fn(&Data) -> Answer,
) -> Result<(), Box<dyn Error>> {
    let tracing = tracing::configure()?;
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(input_path);

    // Span guards end their spans when they leave scope.
    // We use nested blocks rather than flattening the code and calling drop(guard).
    let (answer1, answer2) = {
        let _run = tracing.span("run");
        let text = {
            let _read = tracing.span("read");
            read_file(&path)?
        };
        let data = {
            let _parse = tracing.span("parse");
            parse(&text)?
        };
        let _solve = tracing.span("solve");
        let answer1 = {
            let _part1 = tracing.span("part1");
            part1(&data)
        };
        let answer2 = {
            let _part2 = tracing.span("part2");
            part2(&data)
        };
        (answer1, answer2)
    };

    println!("Part 1: {answer1}");
    println!("Part 2: {answer2}");
    Ok(())
}
