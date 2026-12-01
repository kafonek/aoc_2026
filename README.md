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
  Cargo.toml             Workspace/package with one executable
  Cargo.lock
  src/
    main.rs              Selects the Rust day you are working on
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

Rust’s `main.rs` selects a day module; Python keeps an entry point in each day
script. Both select the sample and hand the functions to the shared runner:
`run("data/samples/day01.txt", parse, part1, part2)`. The runner calls the shared
`read_file` helper, parses once, and supplies the same data to both solvers.
Keeping file loading in the runner allows it to instrument every step.

The libraries show the sequence explicitly: **read → parse → part1 → part2 →
print**. Rust's generic `Borrow` bound lets a parsed `Vec<u32>` supply a `&[u32]`
to either solver without copying. Python uses a `TypeVar` for the shared data
type. There is no custom puzzle trait, directory discovery, or dynamic dispatch
of days. Rust’s `main.rs` and the Python filename select the day.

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

Or work from `rust/` with `cargo run`, and from `python/` with
`uv run day01.py`. Each default sample path is resolved relative to the repo,
so these commands work from either directory. Explicit input paths are relative
to your current working directory:

```sh
cargo run --manifest-path rust/Cargo.toml --release -- data/real/day01.txt
uv run --project python python/day01.py data/real/day01.txt
```

## Environment variables and tracing

```sh
AOC_DAY=day01 AOC_INPUT=data/real/day01.txt just run
AOC_TRACE=0 just run
AOC_TRACE=1 cargo run --manifest-path rust/Cargo.toml --release
AOC_TRACE=1 uv run --project python python/day01.py
```

Explicit day/input arguments override environment defaults. `AOC_DAY` is a
convenience for just; Rust still runs the module selected in `main.rs`. The
Rust entry point rejects an `AOC_DAY` mismatch so a recipe cannot silently run
one Rust puzzle against a different Python puzzle. It does not dispatch days.
`AOC_INPUT` is supported by both libraries. Without an override, the input is the
sample. `just run` enables tracing by default; raw commands default to tracing off.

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
input files. In `rust/src/main.rs`, change `mod day01`, `use day01 as day`,
and `stringify!(day01)` to reference `day02`. No `Cargo.toml` edits are needed.
Expose the new module’s `parse`, `part1`, and `part2` functions with `pub`.
Then use `cargo run` from `rust/`, or `just run day02` from the repo root.
The Python entry point supplies its sample path and functions to its runner.

```sh
cargo fmt --manifest-path rust/Cargo.toml --all -- --check
cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets -- -D warnings
just run day01
```

There are no unit tests or test recipe; inspect known sample answers and the
labeled output manually.
