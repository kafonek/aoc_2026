# Advent of Code 2026: Rust and Python

[![CI](https://github.com/kafonek/aoc_2026/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/kafonek/aoc_2026/actions/workflows/ci.yml)

This repository is a learning tool for comparing Rust and Python implementations
of Advent of Code problems. The solutions use similar problem-solving approaches in both
languages, prioritizing readable code and making differences in syntax and
performance easy to explore.

## Install the tools

- [Rust and Cargo](https://rust-lang.org/install) via rustup: this repository pins Rust 1.100.0.
- [uv](https://docs.astral.sh/uv/getting-started/installation/) manages Python.
  See [installing Python](https://docs.astral.sh/uv/guides/install-python/);
  this project needs Python 3.10+.
- [just](https://just.systems/man/en/packages.html) 1.46+: `brew install just` or
  `cargo install just`.
- [Hyperfine](https://github.com/sharkdp/hyperfine#installation):
  `brew install hyperfine` or `cargo install hyperfine --locked`.

`rust-toolchain.toml` selects Rust 1.100.0 automatically when you run Cargo
from this repository or its subdirectories. With rustup installed, missing
toolchain components are downloaded on first use, including rustfmt and Clippy.
The committed `rust/Cargo.lock` fixes dependency versions as well.

Run `uv sync --project python` from the repository root. The just recipes use
Bash; use WSL on Windows.

## Structure

```text
data/
  day01.txt, day02.txt, ...        Real puzzle input, one file per day
python/
  day01.py, day02.py, ...          Parsing, solving, and sample tests
  grid.py                          Shared grid and coordinate primitives
  lib.py                           Shared file reader and instrumented pipeline
  tracing.py                       Custom timing-tree display for "just run"
  pyproject.toml
  uv.lock
rust/
  Cargo.toml                       Workspace/package; binaries discovered automatically
  Cargo.lock
  src/
    bin/
      day01.rs, day02.rs, ...      Parsing, solving, and sample tests
    grid.rs                        Shared grid and coordinate primitives
    lib.rs                         Shared file reader and instrumented pipeline
    tracing.rs                     Custom timing-tree display for "just run"
justfile                           Run and benchmark both languages
```

Advent of Code solutions generally involve reading an input file, parsing it
into useful data structures, and solving two related problems. These steps
are separated into functions:

- `read_file`: file path → text, provided by each language's library.
- `parse`: text → structured data, defined for each day.
- `part1` and `part2`: structured data → answers, defined for each day.

The `run` functions in `lib.rs` and `lib.py` connect these steps, read and parse
once, and reuse the data for both parts. They also trace each step separately,
keeping instrumentation out of the puzzle-solving functions.

## Run and compare

Use `just run <day>` from the repository root to run both languages and inspect
their answers and timing breakdowns:

```sh
just run day01
```

Rust runs in release mode. Both languages always use `data/<day>.txt`.
Puzzle examples live in tests, not input files. The run output below is the
third consecutive invocation after two warm-ups, not an average or selected
fastest run.

Actual output from a local `just run day01` (real input):

```text
Rust:
Timing (one run; parent includes children):
  run                    0.206 ms
    read                 0.063 ms
    parse                0.026 ms
    solve                0.114 ms
      part1              0.060 ms
      part2              0.054 ms
Part 1: 64195560
Part 2: 294123312

Python:
Timing (one run; parent includes children):
  run                    0.644 ms
    read                 0.049 ms
    parse                0.126 ms
    solve                0.401 ms
      part1              0.245 ms
      part2              0.132 ms
Part 1: 64195560
Part 2: 294123312
```

Durations are in milliseconds. Parent spans include their children and tracing
overhead; do not add parent and child durations together. The root excludes
process startup and answer printing. These are single-run observations, useful
for seeing where work happens rather than establishing reliable speed ratios.

`just run` timings can be misleading, particularly for file reading: filesystem
caching and scheduling can make reruns look quite different. Parse and solve
timings are generally more consistent, though tiny inputs still produce noise.
Use `just bench` for repeated wall-clock comparisons between the languages.

Use `just bench <day>` for repeated whole-process time and memory comparisons.
Like `just run`, it always uses `data/<day>.txt`:

```sh
just bench day01
just bench day01 --runs 100
```

Actual output from `just bench day01 --runs 100` (build status omitted):

```text
Benchmark 1: Rust (100 runs)
                mean     ±       σ          min     …     max
  Wall Time      6.6 ms  ±     1.2 ms       4.2 ms  …     9.9 ms
  Memory         1.8 MiB ±     0.0 MiB      1.8 MiB …     1.8 MiB

Benchmark 2: Python (100 runs)
                mean     ±       σ          min     …     max
  Wall Time     22.1 ms  ±     1.5 ms      19.2 ms  …    25.6 ms          +233.6%  (3.3x slower)
  Memory        19.3 MiB ±     0.1 MiB     19.1 MiB …    19.6 MiB         +962.5%  (10.6x more)
```

These examples use Day 1's real input on macOS 26.7.3 (arm64), Rust 1.100.0,
Python 3.14.0, and Hyperfine 2.0.0. Answers should match; timings and memory
usage will vary by machine and run. The timing tree covers only the in-process
pipeline, while Hyperfine measures the entire process, so their durations are
not directly interchangeable.

Hyperfine runs both programs with tracing disabled. It performs three warm-ups
and then the requested number of measurements (default 10). Compilation and uv
setup happen beforehand; `--shell=none` avoids an intermediate shell per run.
Wall time includes startup, reading, parsing, solving, output, and shutdown.
Memory reporting requires Hyperfine 2.0+ and includes the language runtime.
Repeated reads usually benefit from the OS cache.

Compare the printed answers yourself before interpreting performance results.
Neither recipe automatically checks that the answers match.

## Development

Each day's development process roughly breaks down into these steps:

1. Read the problem and download the real puzzle input to `data/<day>.txt`.
2. Start in Rust: create `rust/src/bin/<day>.rs`.
3. Define the `Data` and `Answer` types, add empty parsing and solving functions,
   and write a test with the sample input and answer from the problem. Run it
   and watch it fail.
4. Implement parsing and solving until the sample test passes.
5. Run the code against the real input and submit the answer on the puzzle page.
6. Once the answer is accepted, write `python/<day>.py` the same way, using the
   same algorithm and the same sample tests.

During development, run commands from the language's directory: `rust/` or
`python/`. For example, Day 1's sample tests run with:

```sh
# From rust/:
cargo test --bin day01

# From python/:
uv run python -m unittest day01
```

Development proceeds one part at a time. Once Part 1's sample passes, the
solution can run against real input before Part 2 exists. The Rust entry point
looks like this:

```rust
use std::{error::Error, path::Path};

fn main() -> Result<(), Box<dyn Error>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../data/day01.txt");
    let text = aoc_2026::read_file(&path)?;
    let data = parse(&text)?;
    println!("{}", part1(&data));
    Ok(())
}
```

And in Python:

```python
from pathlib import Path
from lib import read_file

if __name__ == "__main__":
    path = Path(__file__).resolve().parents[1] / "data/day01.txt"
    data = parse(read_file(path))
    print(part1(data))
```

These commands run the solutions directly during development:

```sh
# From rust/:
cargo run --bin day01

# From python/:
uv run day01.py
```

Raw Rust commands use a debug build unless `--release` is specified. Input paths
resolve relative to the repository, even when running from a language directory.

Once both parts are ready, the entry point uses the shared runner for answers and timing:

```rust
fn main() -> Result<(), Box<dyn Error>> {
    aoc_2026::run("data/day01.txt", parse, part1, part2)
}
```

```python
from lib import run

if __name__ == "__main__":
    run("data/day01.txt", parse, part1, part2)
```

Then `just run day01` and `just bench day01` compare the two implementations.
Cargo discovers each day's binary in `rust/src/bin/` automatically.

## Continuous integration

[GitHub Actions](https://github.com/kafonek/aoc_2026/actions/workflows/ci.yml)
runs on pushes to `main` and pull requests targeting `main`. The badge above
shows the status of the latest CI run on `main`.

The workflow checks Rust formatting, Clippy, and sample tests, plus Python
formatting, linting, and sample tests. Python linting uses Ruff, installed as a
development dependency by `uv sync`. There is no coverage reporting.

From `rust/`, these commands check formatting and lint warnings before committing:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

The Python checks can also run locally from `python/`:

```sh
uv run ruff format --check .
uv run ruff check .
uv run python -m unittest discover -s . -p 'day*.py'
```

## Optional tracing and environment defaults

```sh
AOC_DAY=day01 just run
AOC_TRACE=0 just run day01
AOC_TRACE=1 cargo run --manifest-path rust/Cargo.toml --release --bin day01
AOC_TRACE=1 uv run --project python python/day01.py
```

Explicit recipe arguments override environment defaults. `AOC_DAY` selects the
day for just; raw commands select their binary or script explicitly.
`just run` enables tracing by default, raw commands leave it off, and
`just bench` always forces it off.

Rust uses `tracing`; Python uses OpenTelemetry. Output is local, with no collector
or network export. The tracing files handle configuration and presentation.
When disabled, Rust skips span creation and Python uses `nullcontext` without
importing OpenTelemetry. Small helper-call costs remain. Tracing reports elapsed
time, not per-span memory allocations.
