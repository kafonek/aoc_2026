# Advent of Code 2026 · Python + Rust

Learn Rust by solving problems in small, explainable steps, with a matching
Python implementation alongside each Rust solution. Readability comes first;
performance comparisons use the same underlying approach.

## The first lesson: a place for everything

```text
Cargo.toml                  Cargo workspace: groups Rust packages
Cargo.lock                  Reproducible Rust dependency resolution
rust/
  Cargo.toml                One package; no dependencies to start
  src/bin/day00.rs          One independently runnable program per day
python/
  aoc_2026/day00.py         Matching Python module per day
  tests/test_day00.py       Python standard-library tests
inputs/
  examples/day00.txt       Shared practice input, committed
  day01.txt                Your personal input, ignored by Git
lessons/day00.md            Problem breakdown and language comparison
AGENTS.md                   Teaching and implementation guidance for agents
AGENT.md                    Link to the same guidance
```

Cargo is Rust's build and package tool. A workspace lets us run checks from the
repository root. We start with just one package: Cargo discovers each file in
`src/bin/` as an executable, so a new day does not need a new package or registry
of solutions. Rust's unit tests live beside the code they test.

Python needs no dependency installation or build step here. `PYTHONPATH=python`
tells it where to find our `aoc_2026` package. A `pyproject.toml`, dependency
manager, and shared runner can wait until they solve an actual problem.

Both implementations read the same input file and expose `parse`, `part1`, and
`part2`. This makes the problem-solving steps easy to compare while keeping
file handling separate from the algorithm. We use only standard libraries.

## Run the practice problem

Use Rust 1.85+ (edition 2024), Cargo, and Python 3.10+. Run these commands from
the repository root in a POSIX shell:

```sh
cargo run --bin day00 -- inputs/examples/day00.txt
PYTHONPATH=python python3 -m aoc_2026.day00 inputs/examples/day00.txt
```

Both print:

```text
Part 1: 6
Part 2: 2
```

Day 00 is an invented warm-up, not an Advent of Code puzzle. Start with the
[walkthrough](lessons/day00.md), then compare the two source files.

## Check the work

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
PYTHONPATH=python python3 -m unittest discover -s python/tests
```

Use `cargo fmt --all` to apply Rust formatting. Python tests use `unittest`,
which ships with Python.

## Add a puzzle day

1. Create `rust/src/bin/day01.rs` and `python/aoc_2026/day01.py`, using day 00
   as a guide to the function and entry-point structure.
2. Save your personal input to `inputs/day01.txt`. Keep it out of Git.
3. Add matching tests and a small shareable practice fixture if useful.
4. Write `lessons/day01.md`: link the puzzle, decompose the problem, trace an
   example, explain the Rust concepts, and describe complexity.
5. Run both implementations on the same input and check that answers agree.

Replace `day00` in the run commands with `day01` and use your input path.
Add days as we solve them; there are no empty placeholder solutions.

## Compare performance thoughtfully

Build with `cargo build --release --bin day00`, then run
`target/release/day00 inputs/examples/day00.txt`. Compilation should be outside
the measured interval. Compare against Python on the same input, verify answers,
and repeat measurements. Record language versions, machine, input size, and
whether startup, file I/O, and parsing are included. This tiny warm-up mostly
measures overhead; meaningful speed comparisons need larger workloads.

Keep the algorithms comparable and explain differences before attributing a
speedup to the language. Cross-language bindings such as PyO3 are left as a
future exercise for the reader.
