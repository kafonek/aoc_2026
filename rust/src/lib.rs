//! Shared pipeline; day files supply plain parsing and solving functions.

use std::{
    borrow::Borrow,
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
};
use tracing::info_span;
use tracing_subscriber::prelude::*;

pub mod day01;
mod telemetry;

pub fn read_file(path: &Path) -> std::io::Result<Vec<u8>> {
    fs::read(path)
}

/// Read once, parse once, and pass the same data to both parts.
/// Borrow allows a parsed Vec<u32> to be passed to solvers taking &[u32].
pub fn run<Data, Input: ?Sized>(
    default_path: &str,
    parse: impl Fn(&[u8]) -> Result<Data, Box<dyn Error>>,
    part1: impl Fn(&Input) -> Result<u128, &'static str>,
    part2: impl Fn(&Input) -> Result<u128, &'static str>,
) -> Result<(), Box<dyn Error>>
where
    Data: Borrow<Input>,
{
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
            let answer1 = info_span!("part1").in_scope(|| part1(data.borrow()))?;
            let answer2 = info_span!("part2").in_scope(|| part2(data.borrow()))?;
            Ok::<_, Box<dyn Error>>((answer1, answer2))
        })
    })?;

    println!("Part 1: {answer1}");
    println!("Part 2: {answer2}");
    Ok(())
}
