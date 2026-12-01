//! Shared input, output, and phase timing; each day supplies parsing and solving.

use std::{env, error::Error, fs, hint::black_box, path::PathBuf, time::Instant};

/// Run a day's parser and solver, optionally reporting average phase timings.
/// T is the parsed data type: for day 1, Vec<u32>.
pub fn run<T, E>(
    default_path: &str,
    parse: impl Fn(&str) -> Result<T, E>,
    solve: impl Fn(&T) -> Result<(u128, u128), &'static str>,
) -> Result<(), Box<dyn Error>>
where
    E: Error + 'static,
{
    let mut path = env::var_os("AOC_INPUT").map(PathBuf::from);
    let mut timings = false;
    let mut repeats = 1_u32;
    let mut args = env::args_os().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--timings" {
            timings = true;
        } else if arg == "--repeat" {
            repeats = args
                .next()
                .ok_or("--repeat needs a count")?
                .to_str()
                .ok_or("invalid repeat count")?
                .parse()?;
        } else if arg.to_string_lossy().starts_with('-') {
            return Err(format!("unknown option: {}", arg.to_string_lossy()).into());
        } else {
            path = Some(PathBuf::from(arg));
        }
    }
    if repeats == 0 {
        return Err("repeat count must be positive".into());
    }
    let path = path.unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(default_path));
    let mut elapsed = [0.0; 4];
    let mut answers = (0, 0);
    for _ in 0..repeats {
        let start = Instant::now();
        let bytes = fs::read(&path)?;
        let after_read = Instant::now();
        let text = String::from_utf8(bytes)?;
        let data = parse(&text)?;
        let after_parse = Instant::now();
        answers = black_box(solve(black_box(&data))?);
        let after_solve = Instant::now();
        elapsed[0] += (after_read - start).as_secs_f64();
        elapsed[1] += (after_parse - after_read).as_secs_f64();
        elapsed[2] += (after_solve - after_parse).as_secs_f64();
        elapsed[3] += (after_solve - start).as_secs_f64();
    }
    println!("Part 1: {}", answers.0);
    println!("Part 2: {}", answers.1);
    if timings {
        println!("Rust phase means ({repeats} runs; milliseconds):");
        for (label, seconds) in [
            "Read bytes",
            "Decode + parse",
            "Solve both parts",
            "In-process total",
        ]
        .into_iter()
        .zip(elapsed)
        {
            println!("  {label}: {:.6}", seconds * 1000.0 / f64::from(repeats));
        }
    }
    Ok(())
}
