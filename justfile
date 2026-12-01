# Just names the recipes and their defaults; the indented scripts are Bash.
# Pass recipe arguments to Bash as $1, $2, etc., preserving spaces in paths.
set positional-arguments

# Run both languages; optional input, --release, and --timings (after the day).
run day=env("AOC_DAY", "day01") *args:
    #!/usr/bin/env bash
    set -eo pipefail
    # The first argument is the day; shift leaves optional flags/input in "$@".
    day="$1"
    shift
    # ${day#day} removes the "day" prefix: day01 becomes 01.
    # Use AOC_INPUT if set, otherwise this day's sample.
    input="${AOC_INPUT:-src/day_${day#day}/sample_data.txt}"
    # Arrays keep Cargo flags separate from flags passed to both solutions.
    cargo_flags=()
    solve_flags=()
    for arg in "$@"; do
        case "$arg" in
            --release) cargo_flags+=(--release) ;;
            --timings) solve_flags+=(--timings) ;;
            --*) echo "Unknown option: $arg" >&2; exit 1 ;;
            *) input="$arg" ;;
        esac
    done
    # Equivalent to: cargo run --bin day01 [--release] -- <input> [--timings]
    echo "Rust:"
    cargo run --quiet "${cargo_flags[@]}" --bin "$day" -- "$input" "${solve_flags[@]}"
    # Equivalent to: uv run python -m src.day_01.solve <input> [--timings]
    echo
    echo "Python:"
    uv run python -m "src.day_${day#day}.solve" "$input" "${solve_flags[@]}"

# Show phase timings, then compare whole-process runtime with Hyperfine.
bench day=env("AOC_DAY", "day01") input=env("AOC_INPUT", "src/" + replace(day, "day", "day_") + "/sample_data.txt") repeats="10":
    #!/usr/bin/env bash
    set -euo pipefail
    command -v hyperfine >/dev/null || { echo "Install Hyperfine: see README.md" >&2; exit 1; }
    # Export paths so Hyperfine's child shells can reuse them safely.
    export AOC_DAY="$1" AOC_INPUT="$2"
    export AOC_MODULE="src.day_${1#day}.solve"
    # Build and locate Python before timing; benchmark the executables directly.
    cargo build --release --target-dir target --bin "$AOC_DAY"
    AOC_PYTHON=$(uv run python -c 'import sys; print(sys.executable)')
    export AOC_PYTHON
    # Compare answers before interpreting any performance results.
    rust_output=$("target/release/$AOC_DAY" "$AOC_INPUT")
    python_output=$("$AOC_PYTHON" -m "$AOC_MODULE" "$AOC_INPUT")
    if [[ "$rust_output" != "$python_output" ]]; then
        echo "Rust and Python outputs differ; skipping benchmark." >&2
        exit 1
    fi
    # First measure phases inside each program, then whole processes below.
    "target/release/$AOC_DAY" "$AOC_INPUT" --timings --repeat "$3"
    "$AOC_PYTHON" -m "$AOC_MODULE" "$AOC_INPUT" --timings --repeat "$3"
    hyperfine --shell=bash --warmup 3 --runs "$3" \
        --command-name Rust '"target/release/$AOC_DAY" "$AOC_INPUT"' \
        --command-name Python '"$AOC_PYTHON" -m "$AOC_MODULE" "$AOC_INPUT"'
