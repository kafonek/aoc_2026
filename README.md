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

Run `uv sync` in the repository root. There are no third-party Python or Rust
library dependencies. Recipes use Bash; on Windows, use WSL.

## Structure

```text
Cargo.toml              One workspace/package, one named Rust binary per day
pyproject.toml          Non-packaged uv project
justfile                run and bench recipes
src/
  lib.rs                Shared Rust input, output, and timing helper
  lib.py                Matching Python helper
  day_01/
    solve.rs            Parsing and solving, plus Rust unit tests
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

Rust's helper is generic over the parsed type `T`; Python expresses the same
relationship with a `TypeVar`. Each day supplies ordinary parsing and solving
functions. This gives us common timing without a custom puzzle trait hierarchy.
Keep puzzle-specific parsing in the day's file.

## Run

```sh
just run day01
just run day01 --release
just run day01 src/day_01/real_data.txt --release --timings
```

`--release` selects optimized Rust; Python runs normally. `--timings` displays
phase times for one execution of each program. Put these flags after the day.
The sample answers are `186276` and `193050`; the full input answers are
`64195560` and `294123312`.

Use either toolchain directly when you want to see exactly what runs:

```sh
cargo run --release --bin day01 -- src/day_01/real_data.txt --timings
uv run python -m src.day_01.solve src/day_01/real_data.txt --timings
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

## Benchmark

```sh
just bench day01 src/day_01/real_data.txt 30
```

Rust is compiled in release mode and uv prepares its interpreter before any
measurement. The recipe checks matching answers, then prints two views:

| Measurement | What it includes |
| --- | --- |
| Read bytes | Open the input, read its bytes, and close it |
| Decode + parse | Convert UTF-8 bytes to text and build the day's data structure |
| Solve both parts | Run both parts on already parsed data |
| In-process total | Read + decode/parse + solve, including timer overhead |
| Hyperfine whole-process | Startup, imports/CLI handling, all phases, output, cleanup, and shutdown |

Phase values are arithmetic means over the requested repetitions in one
process (default 10). Reading and parsing happen afresh each repetition;
solving never includes them. Add read and parse times to measure the complete
file-to-data-structure step. In-process total excludes CLI setup, answer printing,
and final input cleanup. Rust uses `black_box` to keep the measured work observable.

Hyperfine separately measures fresh processes, with three warm-ups and the
requested number of measured runs. It discards output and corrects for Bash
startup. Compilation and uv setup are excluded. The gap between phase totals
and whole-process timings helps explain runtime overhead, but these are separate
experiments: subtracting their means is only an approximation.

Repeated file reads usually hit the operating system cache; these are not
cold-disk benchmarks. Tiny Rust phases are sensitive to clock overhead and noise.
Record versions, machine, input size, and repeat count when sharing comparisons.

## Add a day and check changes

Add `src/day_02/solve.rs`, `solve.py`, and input files. Register `day02` in the
root `Cargo.toml` with `path = "src/day_02/solve.rs"`. Use the shared `run` helpers
in the entry points and set the day's default sample path.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
just run day01
```

There are no Python test files or test recipe. Rust keeps unit tests next to
its solution; the benchmark checks matching output between both languages.
