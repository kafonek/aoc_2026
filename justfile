# Just names the recipes and their defaults; the indented scripts are Bash.
# Pass recipe arguments to Bash as $1, $2, etc., preserving spaces in paths.
set positional-arguments

# Run both languages with tracing; Rust always uses an optimized release build.
run day=env("AOC_DAY", "day01") input=env("AOC_INPUT", "data/samples/" + day + ".txt"):
    #!/usr/bin/env bash
    set -euo pipefail
    # The comparison entry point selects the day; main.rs is for local iteration.
    export AOC_DAY="$1"
    # Show spans by default; AOC_TRACE=0 just run disables them.
    export AOC_TRACE="${AOC_TRACE:-1}"
    # Equivalent to: cargo run --manifest-path rust/Cargo.toml --release --bin compare -- <input>
    echo "Rust:"
    cargo run --manifest-path rust/Cargo.toml --quiet --release --bin compare -- "$2"
    # Equivalent to: uv run --project python python/day01.py <input>
    echo
    echo "Python:"
    uv run --project python "python/$1.py" "$2"

# Compare whole-process runtime and memory with Hyperfine.
bench day=env("AOC_DAY", "day01") input=env("AOC_INPUT", "data/samples/" + day + ".txt") repeats="10":
    #!/usr/bin/env bash
    set -euo pipefail
    # Always disable span recording/export during benchmarks.
    export AOC_TRACE=0
    command -v hyperfine >/dev/null || { echo "Install Hyperfine: see README.md" >&2; exit 1; }
    day="$1"
    export AOC_DAY="$day"
    input="$2"
    script="python/$day.py"
    # Build and locate Python before timing; benchmark the executables directly.
    cargo build --manifest-path rust/Cargo.toml --release --target-dir rust/target --bin compare
    python=$(uv run --project python python -c 'import sys; print(sys.executable)')
    # Hyperfine parses command strings even without a shell. Preserve spaces/quotes.
    quote_command() {
        "$python" -c 'import shlex, sys; print(shlex.join(sys.argv[1:]))' "$@"
    }
    rust_command=$(quote_command "rust/target/release/compare" "$input")
    python_command=$(quote_command "$python" "$script" "$input")
    hyperfine --shell=none --warmup 3 --runs "$3" \
        --command-name Rust "$rust_command" \
        --command-name Python "$python_command"
