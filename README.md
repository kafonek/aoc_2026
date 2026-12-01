# Advent of Code 2026 · Python + Rust

Learn Rust through readable solutions paired with the same approach in Python.
Each day keeps its code and input together; teaching discussions live in our
group chats.

## Install the tools

- [Rust and Cargo](https://rust-lang.org/install) via rustup: use stable Rust
  (1.85+ for the 2024 edition).
- [uv](https://docs.astral.sh/uv/getting-started/installation/) manages Python.
  See [installing Python](https://docs.astral.sh/uv/guides/install-python/);
  `uv python install 3.14` installs a supported version. This repo needs 3.10+.
- [just](https://just.systems/man/en/packages.html): `brew install just` or
  `cargo install just`.
- [Hyperfine](https://github.com/sharkdp/hyperfine#installation):
  `brew install hyperfine` or `cargo install hyperfine --locked`.

Run `uv sync` in the repository root. Rust uses `tracing` and
`tracing-subscriber`; Python uses the OpenTelemetry API and SDK. These provide
local tracing only: no collector, service, or network export is configured.
Recipes use Bash; on Windows, use WSL.

## Structure

```text
Cargo.toml              One workspace/package, one named Rust binary per day
pyproject.toml          Non-packaged uv project
justfile                run and bench recipes
src/
  lib.rs                Shared Rust input and output helper
  lib.py                Matching Python helper
  telemetry.py          Opt-in Python console tracing setup
  day_01/
    solve.rs            Rust parsing and solving
    solve.py            Matching Python parsing and solving
    sample_data.txt     Supplied sample, used by default
    real_data.txt       Full input for kafonek’s account
```

Both input files are committed. `real_data.txt` belongs to **kafonek’s Advent of
Code account**; your account may have different input and answers.

The shared helpers read bytes, decode UTF-8, call the day's parser, then pass
the parsed data to its solver. Day 1 parses into `Vec<u32>` in Rust and
`list[int]` in Python. Both parts borrow/reuse this input without changing it.
The solver returns a pair of answers; the helper prints them consistently.
Opt-in tracing surrounds each step, with nested spans for the two puzzle parts.
There are no timing flags, repetition loops, or handwritten phase timers.

Rust's helper is generic over the parsed type `T`; Python expresses the same
relationship with a `TypeVar`. Each day supplies ordinary parsing and solving
functions. This shares input and output behavior without a custom puzzle trait hierarchy.
Keep puzzle-specific parsing in the day's file.

## Run

```sh
just run day01
just run day01 --release
just run day01 src/day_01/real_data.txt --release
```

`--release` selects optimized Rust; Python runs normally. Put this flag after
the day. Both programs print answers under language headers for you to compare.
`just run` enables tracing by default. Raw commands leave it off unless you
set `AOC_TRACE=1`. Use release Rust when comparing languages.

Use `just bench` for repeated whole-process benchmarks.
The sample answers are `186276` and `193050`; the full input answers are
`64195560` and `294123312`.

Use either toolchain directly when you want to see exactly what runs:

```sh
cargo run --release --bin day01 -- src/day_01/real_data.txt
uv run python -m src.day_01.solve src/day_01/real_data.txt
```

Python's `-m` runs the day as a module from the repository root so it can import
`src.lib`, without path manipulation or a `PYTHONPATH` setting. Cargo finds the
Rust executable through its explicit `[[bin]]` entry. Our binary is named
`day01`, not `day-01`.

## Environment-variable alternatives

```sh
AOC_DAY=day01 AOC_INPUT=src/day_01/real_data.txt just run
AOC_DAY=day01 AOC_INPUT=src/day_01/real_data.txt just bench
AOC_INPUT=src/day_01/real_data.txt cargo run --release --bin day01
AOC_INPUT=src/day_01/real_data.txt uv run python -m src.day_01.solve
```

`AOC_DAY` is a default for just, not a Cargo feature. The recipe still calls
`cargo run --bin day01` and the corresponding Python module. `AOC_INPUT` is
understood by both the recipes and shared program helpers. Explicit day/input
arguments override environment defaults; otherwise the default day is `day01`
and the default input is that day's sample.

Explicit commands are easiest to follow in examples and copy into a chat.
Environment variables are useful when repeating commands for the same day or
input. The benchmark also exports them internally so Hyperfine can safely
reuse paths containing spaces in its shell commands.

## Opt-in tracing

```sh
AOC_TRACE=1 cargo run --release --bin day01
AOC_TRACE=1 uv run python -m src.day_01.solve
AOC_TRACE=0 just run day01 --release
```

Both languages produce this span structure:

```text
run
  read       file → bytes
  parse      UTF-8 decoding → day-specific data structure
  solve
    part1
    part2
```

Answers go to stdout; traces go to stderr. Spans are reported when they close,
so child spans print before their parents. Parent durations include children
and tracing overhead; do not add parent and child durations together. The root
span excludes process startup, CLI setup, and answer printing. A trace describes
one execution and is not a reliable benchmark for tiny operations.

Rust uses `info_span!(...).in_scope(...)` for shared steps and
`#[tracing::instrument(skip(ids))]` for part functions. The console subscriber
prints `time.busy` (time entered) and `time.idle` (time alive but not entered).
These are elapsed wall-clock intervals, not CPU utilization. Path, input-byte
count, and record-count fields add context without dumping the input.

Python uses OpenTelemetry's `tracer.start_as_current_span(...)`, both as a
`with` block and as a decorator. `src/telemetry.py` installs a console exporter
with a short duration/attributes formatter only when `AOC_TRACE=1`. OpenTelemetry
owns the timing and parent-child relationships; we only format the output.
This is a standard API that can later export full traces without rewriting the
solver instrumentation. The compact output currently shows span names, elapsed
time, and attributes, rather than the full trace IDs and parent IDs.

See the [Rust tracing guide](https://docs.rs/tracing/latest/tracing/) and
[OpenTelemetry Python instrumentation](https://opentelemetry.io/docs/languages/python/instrumentation/).
Tracing measures durations and metadata; it does not automatically attribute
memory allocations to each span.

## Benchmark

```sh
just bench day01 src/day_01/real_data.txt 30
```

Rust is compiled in release mode and uv prepares its interpreter before any
measurement. The recipe forces `AOC_TRACE=0`, even if your shell has enabled
tracing. No spans are recorded or exported, though disabled instrumentation
checks and the Python API import still have some overhead. Hyperfine handles all repetition: three warm-ups and the requested
number of measured runs (default 10). Our programs run once per invocation.

Hyperfine reports whole-process wall time and, in Hyperfine 2.0+, memory usage.
Time includes startup, imports, reading, parsing, solving, printing, and shutdown.
Memory includes the language runtime as well as the solution's data structures.
Neither measurement isolates parsing or solving. Compilation and uv setup are
excluded, and Hyperfine corrects for the intermediate Bash shell's startup time.

Use `just run` to inspect answers before benchmarking. Neither recipe compares
answers automatically. Hyperfine discards program output during its measurements.

Repeated reads usually hit the operating system cache, so this is not a cold-disk
benchmark. Tiny programs are sensitive to startup overhead and timing noise.
Record versions, machine, input size, and repeat count when sharing comparisons.

## Add a day and check changes

Add `src/day_02/solve.rs`, `solve.py`, and input files. Register `day02` in the
root `Cargo.toml` with `path = "src/day_02/solve.rs"`. Use the shared `run` helpers
in the entry points and set the day's default sample path.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
just run day01
```

There are no unit tests or test recipe. Use the known sample answers and the
labeled output from `just run` to check results manually.
