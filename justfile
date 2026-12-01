# Just names the recipes and their defaults; the indented scripts are Bash.
# Pass recipe arguments to Bash as $1, $2, etc., preserving spaces in paths.
set positional-arguments

# Run both languages with tracing; Rust always uses an optimized release build.
run day=env("AOC_DAY", "day01") input=env("AOC_INPUT", "src/" + replace(day, "day", "day_") + "/sample_data.txt"):
    #!/usr/bin/env bash
    set -euo pipefail
    # Show spans by default; AOC_TRACE=0 just run disables them.
    export AOC_TRACE="${AOC_TRACE:-1}"
    # Equivalent to: cargo run --release --bin day01 -- <input>
    echo "Rust:"
    cargo run --quiet --release --bin "$1" -- "$2"
    # ${1#day} removes the "day" prefix: day01 becomes 01.
    # Equivalent to: uv run python -m src.day_01.solve <input>
    echo
    echo "Python:"
    uv run python -m "src.day_${1#day}.solve" "$2"

# Compare whole-process runtime and memory with Hyperfine.
bench day=env("AOC_DAY", "day01") input=env("AOC_INPUT", "src/" + replace(day, "day", "day_") + "/sample_data.txt") repeats="10":
    #!/usr/bin/env bash
    set -euo pipefail
    # Always disable span recording/export during benchmarks.
    export AOC_TRACE=0
    command -v hyperfine >/dev/null || { echo "Install Hyperfine: see README.md" >&2; exit 1; }
    # Export paths so Hyperfine's child shells can reuse them safely.
    export AOC_DAY="$1" AOC_INPUT="$2"
    export AOC_MODULE="src.day_${1#day}.solve"
    # Build and locate Python before timing; benchmark the executables directly.
    cargo build --release --target-dir target --bin "$AOC_DAY"
    AOC_PYTHON=$(uv run python -c 'import sys; print(sys.executable)')
    export AOC_PYTHON
    hyperfine --shell=bash --warmup 3 --runs "$3" \
        --command-name Rust '"target/release/$AOC_DAY" "$AOC_INPUT"' \
        --command-name Python '"$AOC_PYTHON" -m "$AOC_MODULE" "$AOC_INPUT"'
