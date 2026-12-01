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
  Cargo.toml             Workspace/package; binaries discovered automatically
  Cargo.lock
  src/
    bin/day01.rs         Plain parse, part1, part2 functions and a small main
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

Rust uses Cargo's automatic binary discovery: `rust/src/bin/day01.rs` becomes
`day01`, with its own `fn main()`. Add `src/bin/day02.rs` for another day; no
`Cargo.toml` entry or dispatcher is needed. See [Cargo's layout conventions](https://doc.rust-lang.org/cargo/guide/project-layout.html).

Both language entry points select the sample and pass their plain functions to
`run("data/samples/day01.txt", parse, part1, part2)`. The shared runner reads
once, parses once, instruments both parts, and prints their answers.

Each day names its data and answer types: Rust uses `type Data = Vec<u32>` and
`type Answer = u128`; Python uses `Data: TypeAlias = list[int]` and
`Answer: TypeAlias = int`. Rust parts accept `&Data` so both can reuse the value
without moving or copying it. Python passes the same list object to both parts.

The shared Rust runner has one generic type, `Data`, and accepts plain function
pointers. Python connects its parser and solver signatures with
`Data = TypeVar("Data")`. The day aliases are concrete types; the runners' `Data`
parameters describe whichever type that day uses. All instrumentation stays in
the library; day functions have no decorators or adapter closures.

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
cargo run --manifest-path rust/Cargo.toml --bin day01
uv run --project python python/day01.py
```

Or work from `rust/` with `cargo run --bin day01`, and from `python/` with
`uv run day01.py`. Both default to the sample. For real input:

```sh
cargo run --manifest-path rust/Cargo.toml --release --bin day01 -- data/real/day01.txt
uv run --project python python/day01.py data/real/day01.txt
```

Default paths are resolved relative to the repository; explicit input paths
are relative to your working directory. From `rust/`, use
`cargo run --bin day01 -- ../data/real/day01.txt`.

## Environment variables and tracing

```sh
AOC_DAY=day01 AOC_INPUT=data/real/day01.txt just run
AOC_TRACE=0 just run
AOC_TRACE=1 cargo run --manifest-path rust/Cargo.toml --release --bin day01
AOC_TRACE=1 uv run --project python python/day01.py
```

Explicit recipe arguments override environment defaults. `AOC_DAY` selects the
Rust binary and Python script in just; raw commands select the day explicitly.
`AOC_INPUT` supplies an input path to the shared runners. `just run` enables
tracing; raw commands default to tracing off.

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

The pipeline uses ordinary scopes: Rust's `tracing.span("parse")` returns a
guard that closes when its block ends; Python uses `with span("parse")`.
Tracing configuration and Rust's required tracing macros live in the telemetry
files, leaving the runner free of nested closures and tracing macros.

The display code lives in each language's telemetry file. Rust uses a subscriber
layer for synchronous spans; Python uses OpenTelemetry's span API and a local
exporter. See [Rust tracing](https://docs.rs/tracing/latest/tracing/) and
[Python OpenTelemetry](https://opentelemetry.io/docs/languages/python/instrumentation/).

## Benchmark

```sh
just bench day01 data/real/day01.txt 30
```

The recipe builds release Rust and prepares Python before timing, then forces
`AOC_TRACE=0`. Rust returns no span guard before calling the tracing API. Python uses
standard-library `nullcontext` blocks and does not import OpenTelemetry at all.
Small helper calls/branches remain; this is not a separately compiled,
completely uninstrumented program. Hyperfine launches executables directly with `--shell=none`,
performs three warm-ups, then the requested number of runs (default 10).

It reports whole-process wall time and, with Hyperfine 2.0+, memory usage.
Time includes startup, imports, reading, parsing, solving, output, and shutdown.
Memory includes the language runtime. Compilation, uv setup, and shell startup
are outside the measurement. Repeated reads usually hit the OS cache, so this
is not a cold-disk benchmark. Record versions, hardware, input size, and repeat
count when sharing results.

Use `just run` to inspect answers first. Neither recipe compares them automatically.

## Add a day and check changes

Add `python/day02.py`, `rust/src/bin/day02.rs`, and the corresponding sample/real
input files. Each file has an entry point that passes its sample path and plain
functions to the shared runner. Cargo discovers the Rust binary automatically;
no manifest or shared day-selection list needs updating.

```sh
cargo fmt --manifest-path rust/Cargo.toml --all -- --check
cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets -- -D warnings
just run day01
```

There are no unit tests or test recipe; inspect known sample answers and the
labeled output manually.
