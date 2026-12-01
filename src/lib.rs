//! Shared input and output; each day supplies parsing and solving.

use std::{env, error::Error, fs, path::PathBuf, time::Instant};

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
    let path = env::args_os()
        .nth(1)
        .or_else(|| env::var_os("AOC_INPUT"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(default_path));

    let start = Instant::now();
    let bytes = fs::read(path)?;
    let after_read = Instant::now();
    let text = String::from_utf8(bytes)?;
    let data = parse(&text)?;
    let after_parse = Instant::now();
    let answers = solve(&data)?;
    let after_solve = Instant::now();

    println!("Part 1: {}", answers.0);
    println!("Part 2: {}", answers.1);
    println!(
        "Read bytes: {:.3} ms",
        (after_read - start).as_secs_f64() * 1000.0
    );
    println!(
        "Decode + parse: {:.3} ms",
        (after_parse - after_read).as_secs_f64() * 1000.0
    );
    println!(
        "Solve both parts: {:.3} ms",
        (after_solve - after_parse).as_secs_f64() * 1000.0
    );
    println!(
        "Read-to-answer total: {:.3} ms",
        (after_solve - start).as_secs_f64() * 1000.0
    );
    Ok(())
}
