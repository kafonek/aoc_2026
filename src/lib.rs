//! Shared input and output; each day supplies parsing and solving.

use std::{env, error::Error, fs, path::PathBuf};
use tracing::info_span;
use tracing_subscriber::fmt::format::FmtSpan;

/// Read input, run a day's parser and solver, and print both answers.
/// T is the parsed data type: for day 1, Vec<u32>.
pub fn run<T, E>(
    default_path: &str,
    parse: impl Fn(&str) -> Result<T, E>,
    solve: impl Fn(&T) -> Result<(u128, u128), &'static str>,
) -> Result<(), Box<dyn Error>>
where
    E: Error + 'static,
{
    if env::var("AOC_TRACE").as_deref() == Ok("1") {
        tracing_subscriber::fmt()
            .with_span_events(FmtSpan::CLOSE)
            .with_target(false)
            .with_ansi(false)
            .with_writer(std::io::stderr)
            .try_init()
            .map_err(|error| -> Box<dyn Error> { error })?;
    }
    let path = env::args_os()
        .nth(1)
        .or_else(|| env::var_os("AOC_INPUT"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(default_path));

    let answers = info_span!("run", language = "rust").in_scope(|| {
        let bytes = info_span!("read", path = %path.display()).in_scope(|| fs::read(&path))?;
        let data = info_span!("parse", input_bytes = bytes.len()).in_scope(|| {
            let text = String::from_utf8(bytes)?;
            Ok::<T, Box<dyn Error>>(parse(&text)?)
        })?;
        let answers = info_span!("solve").in_scope(|| solve(&data))?;
        Ok::<_, Box<dyn Error>>(answers)
    })?;

    println!("Part 1: {}", answers.0);
    println!("Part 2: {}", answers.1);
    Ok(())
}
