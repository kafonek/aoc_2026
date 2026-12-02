# Advent of Code 2026: Rust and Python

This repository is a learning tool for comparing Rust and Python implementations
of Advent of Code problems. We use similar problem-solving approaches in both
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
  samples/day01.txt       Sample input
  real/day01.txt          Full puzzle input
python/
  day01.py               Parsing and solving functions
  lib.py                 Shared file reader and instrumented pipeline
  telemetry.py           Timing-tree display
  pyproject.toml
  uv.lock
rust/
  Cargo.toml             Workspace/package; binaries discovered automatically
  Cargo.lock
  src/
    bin/day01.rs          Parsing and solving functions
    lib.rs                Shared file reader and instrumented pipeline
    telemetry.rs          Timing-tree display
justfile                  Run and benchmark both languages
```

Advent of Code solutions generally involve reading an input file, parsing it
into useful data structures, and solving two related problems. We separate
these steps into functions:

- `read_file`: file path → bytes, provided by each language's library.
- `parse`: bytes → structured data, defined for each day.
- `part1` and `part2`: structured data → answers, defined for each day.

The `run` functions in `lib.rs` and `lib.py` connect these steps, read and parse
once, and reuse the data for both parts. They also trace each step separately,
keeping instrumentation out of the puzzle-solving functions.

## Run and compare

Use `just run <day>` from the repository root to run both languages and inspect
their answers and timing breakdowns:

```sh
just run day01                         # Real input (default)
just run day01 --sample                # Sample input
```

Rust runs in release mode. Both languages use the same input. Each example below
is the third consecutive run of its command, after two warm-up runs; these are
single observations, not averages or selected fastest runs.

Actual output from a local `just run day01` (real input):

```text
Rust:
Timing (one run; parent includes children):
  run                    0.117 ms
    read                 0.039 ms
    parse                0.015 ms
    solve                0.062 ms
      part1              0.032 ms
      part2              0.029 ms
Part 1: 64195560
Part 2: 294123312

Python:
Timing (one run; parent includes children):
  run                    0.612 ms
    read                 0.053 ms
    parse                0.091 ms
    solve                0.398 ms
      part1              0.258 ms
      part2              0.119 ms
Part 1: 64195560
Part 2: 294123312
```

Actual output from `just run day01 --sample`:

```text
Rust:
Timing (one run; parent includes children):
  run                    0.045 ms
    read                 0.038 ms
    parse                0.003 ms
    solve                0.003 ms
      part1              0.002 ms
      part2              0.001 ms
Part 1: 186276
Part 2: 193050

Python:
Timing (one run; parent includes children):
  run                    0.255 ms
    read                 0.037 ms
    parse                0.006 ms
    solve                0.153 ms
      part1              0.025 ms
      part2              0.007 ms
Part 1: 186276
Part 2: 193050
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
Like `just run`, it uses `data/real/<day>.txt` by default and accepts `--sample`
for `data/samples/<day>.txt`. The recipes do not accept custom input paths:

```sh
just bench day01
just bench day01 --runs 30                 # Real input, 30 runs
just bench day01 --sample
just bench day01 --sample --runs 30
```

Example sample benchmark output (equivalent to `just bench day01 --sample`)
(sample benchmark; build status omitted):

```text
Benchmark 1: Rust (10 runs)
                mean     ±       σ          min     …     max
  Wall Time      6.0 ms  ±     1.5 ms       4.2 ms  …     9.3 ms
  Memory         1.7 MiB ±     0.0 MiB      1.7 MiB …     1.7 MiB

Benchmark 2: Python (10 runs)
                mean     ±       σ          min     …     max
  Wall Time     36.4 ms  ±     1.1 ms      34.7 ms  …    37.6 ms          +506.8%  (6.1x slower)
  Memory        22.6 MiB ±     0.1 MiB     22.5 MiB …    22.8 MiB        +1241.8%  (13.4x more)
```

These examples were captured on macOS 26.7.3 (arm64), Rust 1.100.0, Python
3.14.0, and Hyperfine 2.0.0. The benchmark above uses the 63-byte Day 1 sample. Answers should match; timings and
memory usage will vary. The tiny sample emphasizes startup overhead. The timing
tree covers only the in-process pipeline, while Hyperfine measures the entire
process, so their durations are not directly interchangeable.

Hyperfine runs both programs with tracing disabled. It performs three warm-ups
and then the requested number of measurements (default 10). Compilation and uv
setup happen beforehand; `--shell=none` avoids an intermediate shell per run.
Wall time includes startup, reading, parsing, solving, output, and shutdown.
Memory reporting requires Hyperfine 2.0+ and includes the language runtime.
Repeated reads usually benefit from the OS cache.

Compare the printed answers yourself before interpreting performance results.
Neither recipe automatically checks that the answers match.

## Development

Work one part at a time:

1. Read the problem statement and explain the rules in your own words.
2. Write a test using the supplied sample and its expected answer.
3. Implement parsing and solving until the sample test passes.
4. Run the solution against the real input.

Each main sample test reads a file, parses its bytes, solves one part, and
asserts the expected answer. Day 2 has a separate `data/samples/day02_part2.txt`
fixture because Part 2 supplies a different example; additional short examples
remain inline in the tests.

Rust sample tests live at the bottom of each day's source file. Python uses
`python/test_samples.py` and the standard-library `unittest` module; no extra
test dependency is needed. Tests check the puzzle's expected answers, not
whether Python and Rust happen to agree.

From the repository root:

```sh
cargo test --manifest-path rust/Cargo.toml --bin day01
uv run --project python python -m unittest discover -s python -p 'test_*.py'
```

Change `day01` to the day you are developing, or use `--workspace` instead of
`--bin day01` to run all Rust tests. Add each new puzzle's link at the top of
its source files.

For a new day, add these files:

```text
data/samples/day02.txt
data/real/day02.txt
python/day02.py
rust/src/bin/day02.rs
```

You do **not** need both parts implemented to start iterating. Begin with
`parse`, print the resulting data, then implement and call `part1`. Add `part2`
when you reach it; no placeholder or dummy answer is needed.

While working on part 1, your Rust entry point can call it directly:

```rust
use std::{error::Error, path::Path};

fn main() -> Result<(), Box<dyn Error>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../data/samples/day01.txt");
    let bytes = aoc_2026::read_file(&path)?;
    let data = parse(&bytes)?;
    println!("{}", part1(&data));
    Ok(())
}
```

The Python equivalent is:

```python
from pathlib import Path
from lib import read_file

if __name__ == "__main__":
    path = Path(__file__).resolve().parents[1] / "data/samples/day01.txt"
    data = parse(read_file(path))
    print(part1(data))
```

These temporary entry points read the sample directly and skip the tracing
runner. To inspect parsing before writing any solver, replace the answer print
with `println!("{data:?}")` in Rust or `print(data)` in Python. Change `day01` to
the day you are working on.

Define a `Data` alias for the parsed representation and an `Answer` alias for
the result. Day 1 uses `Vec<u32>` and `u128` in Rust, and `list[int]` and `int`
in Python. As you implement each function, use these signatures:

| Function | Rust signature for day 1 | Python signature for day 1 |
| --- | --- | --- |
| Parse | `fn parse(bytes: &[u8]) -> Result<Data, Box<dyn Error>>` | `def parse(raw_bytes: bytes) -> Data` |
| Part 1 | `fn part1(ids: &Data) -> Answer` | `def part1(ids: Data) -> Answer` |
| Part 2 | `fn part2(ids: &Data) -> Answer` | `def part2(ids: Data) -> Answer` |

Parsing includes decoding UTF-8. Rust borrows the data for each part; Python
passes the same object to both functions. Keep the input unchanged so both
parts can reuse it. **Once both parts are ready**, switch the entry point to
the shared runner for the standard answer output, input-path handling, and
tracing, as in the completed day 1:

```rust
fn main() -> Result<(), Box<dyn Error>> {
    aoc_2026::run("data/samples/day01.txt", parse, part1, part2)
}
```

```python
if __name__ == "__main__":
    run("data/samples/day01.txt", parse, part1, part2)
```

Cargo automatically discovers binaries in `rust/src/bin/`, so adding a day
does not require a `Cargo.toml` entry or a shared dispatcher.

Run either implementation directly while iterating. From the repository root:

```sh
cargo run --manifest-path rust/Cargo.toml --bin day01
uv run --project python python/day01.py
```

Or, from `rust/`:

```sh
cargo run --bin day01
```

From `python/`:

```sh
uv run day01.py
```

Raw Rust commands use a debug build unless you add `--release`. After connecting
the shared runner, you can also pass a different input path:

```sh
# From rust/
cargo run --release --bin day01 -- ../data/real/day01.txt
# From python/
uv run day01.py ../data/real/day01.txt
```

Default sample paths resolve relative to the repository; explicit paths resolve
relative to your working directory.

Check formatting and Rust lint warnings from the repository root:

```sh
cargo fmt --manifest-path rust/Cargo.toml --all -- --check
cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets -- -D warnings
```

Keep tests focused on the supplied examples. Run tests with Cargo and unittest;
the just recipes remain `run` and `bench` for comparing the implementations.

## Optional tracing and environment defaults

```sh
AOC_DAY=day01 just run
AOC_TRACE=0 just run day01
AOC_TRACE=1 cargo run --manifest-path rust/Cargo.toml --release --bin day01
AOC_TRACE=1 uv run --project python python/day01.py
```

Explicit recipe arguments override environment defaults. `AOC_DAY` selects the
day for just; raw commands select their binary or script explicitly. Only raw
commands support `AOC_INPUT` or an explicit input path. `just run` enables tracing by default, raw
commands leave it off, and `just bench` always forces it off.

Rust uses `tracing`; Python uses OpenTelemetry. Output is local, with no collector
or network export. The telemetry files handle configuration and presentation.
When disabled, Rust skips span creation and Python uses `nullcontext` without
importing OpenTelemetry. Small helper-call costs remain. Tracing reports elapsed
time, not per-span memory allocations.
