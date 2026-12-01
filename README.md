# Advent of Code 2026 · Python + Rust

Learn Rust through readable solutions paired with the same approach in Python.
Teaching discussions live in our group chats.

## Install the tools

- [Rust and Cargo](https://rust-lang.org/install) via rustup: stable Rust, 1.85+.
- [uv](https://docs.astral.sh/uv/getting-started/installation/) manages Python.
  See [installing Python](https://docs.astral.sh/uv/guides/install-python/);
  this project needs Python 3.10+.
- [just](https://just.systems/man/en/packages.html): `brew install just` or
  `cargo install just`.
- [Hyperfine](https://github.com/sharkdp/hyperfine#installation):
  `brew install hyperfine` or `cargo install hyperfine --locked`.

Run `uv sync --project python` from the repository root. Rust uses `tracing` and
`tracing-subscriber`; Python uses OpenTelemetry. Tracing is local console output
only, with no collector or network export. Recipes use Bash; use WSL on Windows.

## Structure

```text
data/
  samples/day01.txt       Supplied sample
  real/day01.txt          Full input for kafonek’s account
python/
  day01.py               Plain parse, part1, part2 functions and a small main
  lib.py                 Shared file reader and instrumented pipeline
  telemetry.py           Timing-tree display
  pyproject.toml
  uv.lock
rust/
  Cargo.toml             Workspace/package; cargo run defaults to main.rs
  Cargo.lock
  src/
    main.rs              Direct read → parse → part1 → print for iteration
    bin/compare.rs       Instrumented two-part entry point for just recipes
    day01.rs             Plain public parse, part1, part2 functions
    lib.rs               Shared file reader and instrumented pipeline
    telemetry.rs         Timing-tree display
justfile                 Run and benchmark both languages
```

Both input files are committed. Full inputs belong to **kafonek’s Advent of Code
account**; your account may have different input and answers.

Each day's functions are ordinary functions, with no tracing decorators:

- `parse`: bytes → structured data (`Vec<u32>` / `list[int]` for day 1).
  UTF-8 decoding belongs here, so the parse span includes decoding.
- `part1`: structured data → first answer.
- `part2`: structured data → second answer.

Rust’s `main.rs` is a small iteration scratchpad. Select a day with the import
and `DAY` constant, then call `read_file`, `parse`, and the part you are working
on directly. It reads that day's sample, prints one answer, and does not enable
tracing, even if `AOC_TRACE` is set. Change `part1` to `part2` when needed.

`rust/src/bin/compare.rs` is the separate entry point for just recipes. It selects
the requested day and passes its plain functions to the shared runner. The
runner reads once, parses once, then instruments both parts and prints answers.
Python's day scripts still call their shared runner directly.

The library keeps the file reader and instrumented pipeline reusable. Rust's
`Borrow` bound lets a parsed vector supply slices to the solvers without copying.
The day functions stay undecorated; all instrumentation lives in the runner.

## Run

From the repository root:

```sh
just run
just run day01 data/real/day01.txt
```

This runs optimized release Rust and Python, with labeled answers and timing
trees. The sample answers are `186276` and `193050`; the full input answers are
`64195560` and `294123312`.

During development, run either language directly:

```sh
cargo run --manifest-path rust/Cargo.toml
uv run --project python python/day01.py
```

Or work from `rust/` with `cargo run`, and from `python/` with `uv run day01.py`.
Rust's iteration entry point always uses the selected sample. Its path is based
on the manifest directory, so it also works when invoked from the repo root.

For full-input runs, use the comparison entry point or just:

```sh
cargo run --manifest-path rust/Cargo.toml --release --bin compare -- data/real/day01.txt
uv run --project python python/day01.py data/real/day01.txt
```

## Environment variables and tracing

```sh
AOC_DAY=day01 AOC_INPUT=data/real/day01.txt just run
AOC_TRACE=0 just run
AOC_TRACE=1 cargo run --manifest-path rust/Cargo.toml --release --bin compare
AOC_TRACE=1 uv run --project python python/day01.py
```

Explicit recipe arguments override environment defaults. `AOC_DAY` selects the
day in the comparison entry point; `AOC_INPUT` supplies an input path to the
shared runners. These settings do not change the iteration scratchpad in
`main.rs`. `just run` enables tracing; raw comparison commands default to off.

The runners add spans around function calls without modifying those functions:

```text
run
  read
  parse
  solve
    part1
    part2
```

Both languages display a parent-first timing tree in milliseconds on stderr;
answers go to stdout. Parent durations include children and instrumentation
overhead, so do not add parent and child durations together. The root excludes
startup, CLI setup, and answer printing. These are illustrative single-run
measurements, not stable benchmark averages. Tracing does not attribute memory
to individual spans.

The display code lives in each language's telemetry file. Rust uses a subscriber
layer for synchronous spans; Python uses OpenTelemetry's span API and a local
exporter. See [Rust tracing](https://docs.rs/tracing/latest/tracing/) and
[Python OpenTelemetry](https://opentelemetry.io/docs/languages/python/instrumentation/).

## Benchmark

```sh
just bench day01 data/real/day01.txt 30
```

The recipe builds release Rust and prepares Python before timing, then forces
`AOC_TRACE=0`. No spans are recorded/exported, though disabled API checks/imports
still have overhead. Hyperfine launches executables directly with `--shell=none`,
performs three warm-ups, then the requested number of runs (default 10).

It reports whole-process wall time and, with Hyperfine 2.0+, memory usage.
Time includes startup, imports, reading, parsing, solving, output, and shutdown.
Memory includes the language runtime. Compilation, uv setup, and shell startup
are outside the measurement. Repeated reads usually hit the OS cache, so this
is not a cold-disk benchmark. Record versions, hardware, input size, and repeat
count when sharing results.

Use `just run` to inspect answers first. Neither recipe compares them automatically.

## Add a day and check changes

Add `python/day02.py`, `rust/src/day02.rs`, and the corresponding sample/real
input files. Export the Rust module with `pub mod day02;` in `rust/src/lib.rs`.
In `main.rs`, change the day import and `DAY` constant, then iterate with
`cargo run`. No Cargo manifest changes are needed. When ready for comparison,
add the day to the match in `rust/src/bin/compare.rs`. Keep `parse`, `part1`, and
`part2` public. The Python script passes its sample and functions to its runner.

```sh
cargo fmt --manifest-path rust/Cargo.toml --all -- --check
cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets -- -D warnings
just run day01
```

There are no unit tests or test recipe; inspect known sample answers and the
labeled output manually.
