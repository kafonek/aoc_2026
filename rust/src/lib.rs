//! Shared pipeline; day files supply plain parsing and solving functions.

use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
};
use tracing::info_span;
use tracing_subscriber::prelude::*;

mod telemetry;

pub fn read_file(path: &Path) -> std::io::Result<Vec<u8>> {
    fs::read(path)
}

/// Read once, parse once, and pass the same data to both parts.
/// Data is the type returned by the day's parser and borrowed by both parts.
// Keep the parser signature visible here so the full data flow is easy to read.
#[allow(clippy::type_complexity)]
pub fn run<Data>(
    default_path: &str,
    parse: fn(&[u8]) -> Result<Data, Box<dyn Error>>,
    part1: fn(&Data) -> Result<u128, &'static str>,
    part2: fn(&Data) -> Result<u128, &'static str>,
) -> Result<(), Box<dyn Error>> {
    if env::var("AOC_TRACE").as_deref() == Ok("1") {
        tracing_subscriber::registry()
            .with(telemetry::TimingTree)
            .try_init()?;
    }
    let path = env::args_os()
        .nth(1)
        .or_else(|| env::var_os("AOC_INPUT"))
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join(default_path)
        });

    let (answer1, answer2) = info_span!("run", language = "rust").in_scope(|| {
        let bytes = info_span!("read", path = %path.display()).in_scope(|| read_file(&path))?;
        let data = info_span!("parse", input_bytes = bytes.len()).in_scope(|| parse(&bytes))?;
        info_span!("solve").in_scope(|| {
            let answer1 = info_span!("part1").in_scope(|| part1(&data))?;
            let answer2 = info_span!("part2").in_scope(|| part2(&data))?;
            Ok::<_, Box<dyn Error>>((answer1, answer2))
        })
    })?;

    println!("Part 1: {answer1}");
    println!("Part 2: {answer2}");
    Ok(())
}
