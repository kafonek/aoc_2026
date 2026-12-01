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
  AGENTS.md               Teaching and implementation guidance
  src/
    lib.rs                Shared Rust input loading
    day_01/
      solve.rs            Rust parsing, part 1, entry point, and unit tests
      solve.py            Matching Python implementation
      test_solve.py       Python unit tests
      sample_01.txt       Supplied sample input, committed
      kafonek_01.txt      Personal input, ignored by Git
      README.md           Algorithm walkthrough and teaching topics
```

Each day keeps the problem, both implementations, and input together. Python
files run directly: no nested package or `PYTHONPATH` configuration is needed.
The root uv project manages the environment without building a Python package.

Cargo is Rust's build and package tool. Our workspace starts with one package.
`src/lib.rs` is its shared library, and each day's `solve.rs` is registered as a
binary in `Cargo.toml`. Cargo selects the day, so we do not need a dispatching
`src/main.rs`. Each day has one executable. Add part 2 when it is available,
reusing parsed input where appropriate.

Keep day-specific parsing and data structures with the solution: those are part
of the lesson. Extract shared helpers when repetition makes them useful.

## Run both languages

From the repository root:

```sh
just run day01
just run day01 src/day_01/kafonek_01.txt
```

The sample prints `Part 1: 186276` in each language. Both programs default to
`sample_01.txt`; pass a personal input path explicitly. Personal inputs are not
included in a clone of the repository.

You can run either language directly, without just:

```sh
cargo run --bin day01
uv run src/day_01/solve.py
```

Both accept an optional input path. Start with the
[Day 1 walkthrough](src/day_01/README.md) for frequency counting, sorting, and
how those ideas map to Rust. Part 2 will be added when its prompt is available.

## Compare performance

```sh
just bench day01
just bench day01 src/day_01/kafonek_01.txt 20
```

The recipe builds release Rust and prepares the uv environment, then checks
that both programs print matching answers. Hyperfine performs three warm-up
runs followed by 10 measured runs per language (or the count you provide),
reporting timing statistics and a relative comparison.

These are **whole-program timings**: process startup, file reading, parsing,
and solving the implemented parts are included. Hyperfine discards program output during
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

1. Create `src/day_02/` with `solve.rs`, `solve.py`, tests, and a teaching README.
   Use day 1 as a guide; keep matching parsing and solving functions.
2. Add a binary entry to the root `Cargo.toml`:

   ```toml
   [[bin]]
   name = "day02"
   path = "src/day_02/solve.rs"
   ```

3. Commit `sample_02.txt` and use it as the default input in both programs.
   Save personal input to `src/day_02/kafonek_02.txt` (ignored by Git).
4. Explain the problem decomposition, trace a small example, and connect it to
   Rust concepts in the day's README. Link the puzzle rather than copying it.
5. Run `just run day02`, then `just bench day02` when ready to compare timings.
   Pass a personal input path as the second argument when needed.

## Development checks

There is no test recipe; use the tools directly:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
uv run python -m unittest discover -s src/day_01
```

Run Python discovery separately for each implemented day's directory. Rust unit
tests live beside each solution. Use `cargo fmt --all` to apply Rust formatting.
