# Advent of Code 2026 · Python + Rust

Learn Rust by solving problems in small, explainable steps, with a matching
Python implementation alongside each Rust solution. Readability comes first;
performance comparisons use the same underlying approach.

## Install the tools

- [Rust and Cargo via rustup](https://rust-lang.org/install): install the stable
  toolchain. This project uses Rust's 2024 edition (Rust 1.85 or newer).
- [uv](https://docs.astral.sh/uv/getting-started/installation/): manages the Python
  environment. Follow its [Python installation guide](https://docs.astral.sh/uv/guides/install-python/)
  if you need Python; `uv python install 3.14` installs a supported version.
  The project supports Python 3.10 or newer.
- [just](https://just.systems/man/en/packages.html): runs the two recipes in our
  `justfile`. For example, use `brew install just` on macOS or `cargo install just`
  after installing Rust. The linked guide covers other platforms.
- [Hyperfine](https://github.com/sharkdp/hyperfine#installation): benchmarks the
  two programs. Install with `brew install hyperfine` or `cargo install hyperfine --locked`.

Run `uv sync` from the repository root to create `.venv` from `uv.lock`.
There are no third-party Python or Rust dependencies yet. The just recipes use
Bash; on Windows, use WSL.

## The first lesson: a place for everything

```text
aoc_2026/
  Cargo.toml              One Rust package in a workspace; named binaries per day
  Cargo.lock              Rust dependency lockfile
  pyproject.toml          Non-packaged Python project managed by uv
  uv.lock                 Python dependency lockfile
  justfile                Two commands: run and bench
  AGENTS.md               Teaching and implementation guidance (AGENT.md links here)
  src/
    lib.rs                Small shared Rust utilities
    day_00/
      solve.rs            Rust: parse, part1, part2, main, and unit tests
      solve.py            Python: parse, part1, part2, and main
      test_solve.py       Python unit tests
      example.txt         Shared practice input
      README.md           Problem breakdown and language comparison
    day_01/               Add this when we tackle the first puzzle
      solve.rs
      solve.py
      test_solve.py
      example.txt
      data.txt            Personal puzzle input, ignored by Git
      README.md
```

Each day keeps the problem, both implementations, and input together. Python
files run directly: no nested package or `PYTHONPATH` configuration is needed.
The root uv project manages the environment without building a Python package.

Cargo is Rust's build and package tool. Our workspace starts with one package.
`src/lib.rs` is its shared library, and each day's `solve.rs` is registered as a
binary in `Cargo.toml`. Cargo selects the day, so we do not need a dispatching
`src/main.rs`. Both parts live in the same executable and share parsed input.

Keep day-specific parsing and data structures with the solution: those are part
of the lesson. Extract shared helpers when repetition makes them useful.

## Run both languages

From the repository root:

```sh
just run day00
just run day00 src/day_00/example.txt
```

Both print `Part 1: 6` and `Part 2: 2`. Day 00 defaults to `example.txt`; future days default to their local
`data.txt`. An explicit input path overrides the default.

You can run either language directly, without just:

```sh
cargo run --bin day00
uv run src/day_00/solve.py
```

Both accept an optional input path. Day 00 is an invented warm-up, not an
Advent of Code puzzle. Start with its [walkthrough](src/day_00/README.md).

## Compare performance

```sh
just bench day00
just bench day00 src/day_00/example.txt 20
```

The recipe builds release Rust and prepares the uv environment, then checks
that both programs print matching answers. Hyperfine performs three warm-up
runs followed by 10 measured runs per language (or the count you provide),
reporting timing statistics and a relative comparison.

These are **whole-program timings**: process startup, file reading, parsing,
and solving both parts are included. Hyperfine discards program output during
measurement and corrects for the intermediate Bash shell's startup time.
Compilation, uv startup, and environment setup are outside the measured commands.
The Python command uses the uv project's interpreter directly. The Rust build
explicitly uses `target/` so its executable has a predictable location.

When sharing results, include the input size, machine details, `rustc --version`,
and `uv run python --version` alongside Hyperfine's report.

Tiny examples mostly measure overhead. Use meaningful input sizes and matching
algorithms before drawing conclusions about language performance. There is no
promised speedup and no PyO3 integration.

## Add a puzzle day

1. Create `src/day_01/` with `solve.rs`, `solve.py`, tests, and a teaching README.
   Use day 00 as a guide; keep matching `parse`, `part1`, and `part2` functions.
2. Add a binary entry to the root `Cargo.toml`:

   ```toml
   [[bin]]
   name = "day01"
   path = "src/day_01/solve.rs"
   ```

3. Save personal input to `src/day_01/data.txt` (ignored by Git). Set the Rust
   input default to `src/day_01/data.txt`, and the Python default to
   `Path(__file__).with_name("data.txt")`. Commit only shareable example fixtures.
4. Explain the problem decomposition, trace a small example, and connect it to
   Rust concepts in the day's README. Link the puzzle rather than copying it.
5. Run `just run day01`, then `just bench day01` when ready to compare timings.

## Development checks

There is no test recipe; use the tools directly:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
uv run python -m unittest discover -s src/day_00
```

Run Python discovery separately for each implemented day's directory. Rust unit
tests live beside each solution. Use `cargo fmt --all` to apply Rust formatting.
