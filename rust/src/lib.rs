//! Shared pipeline; day files supply plain parsing and solving functions.

use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

mod telemetry;

pub fn read_file(path: &Path) -> std::io::Result<Vec<u8>> {
    fs::read(path)
}

/// Read once, parse once, and pass the same data to both parts.
/// Print both answers; with tracing enabled, time reading, parsing, and solving separately.
/// Data is the type returned by the day's parser and borrowed by both parts.
// Keep the parser signature visible here so the full data flow is easy to read.
#[allow(clippy::type_complexity)]
pub fn run<Data>(
    default_path: &str,
    parse: fn(&[u8]) -> Result<Data, Box<dyn Error>>,
    part1: fn(&Data) -> u128,
    part2: fn(&Data) -> u128,
) -> Result<(), Box<dyn Error>> {
    let tracing = telemetry::configure()?;
    let path = input_path(default_path);

    // Span guards end their spans when they leave scope.
    // We use nested blocks rather than flattening the code and calling drop(guard).
    let (answer1, answer2) = {
        let _run = tracing.span("run");
        let bytes = {
            let _read = tracing.span("read");
            read_file(&path)?
        };
        let data = {
            let _parse = tracing.span("parse");
            parse(&bytes)?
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

fn input_path(default_path: &str) -> PathBuf {
    env::args_os()
        .nth(1)
        .or_else(|| env::var_os("AOC_INPUT"))
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join(default_path)
        })
}
