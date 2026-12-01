set positional-arguments

# Run both languages; optional input, --release, and --timings (after the day).
run day=env("AOC_DAY", "day01") *args:
    #!/usr/bin/env bash
    set -eo pipefail
    day="$1"
    shift
    input="${AOC_INPUT:-src/day_${day#day}/sample_data.txt}"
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
    cargo run --quiet "${cargo_flags[@]}" --bin "$day" -- "$input" "${solve_flags[@]}"
    uv run python -m "src.day_${day#day}.solve" "$input" "${solve_flags[@]}"

# Show phase timings, then compare whole-process runtime with Hyperfine.
bench day=env("AOC_DAY", "day01") input=env("AOC_INPUT", "src/" + replace(day, "day", "day_") + "/sample_data.txt") repeats="10":
    #!/usr/bin/env bash
    set -euo pipefail
    command -v hyperfine >/dev/null || { echo "Install Hyperfine: see README.md" >&2; exit 1; }
    export AOC_DAY="$1" AOC_INPUT="$2"
    export AOC_MODULE="src.day_${1#day}.solve"
    cargo build --release --target-dir target --bin "$AOC_DAY"
    AOC_PYTHON=$(uv run python -c 'import sys; print(sys.executable)')
    export AOC_PYTHON
    rust_output=$("target/release/$AOC_DAY" "$AOC_INPUT")
    python_output=$("$AOC_PYTHON" -m "$AOC_MODULE" "$AOC_INPUT")
    if [[ "$rust_output" != "$python_output" ]]; then
        echo "Rust and Python outputs differ; skipping benchmark." >&2
        exit 1
    fi
    "target/release/$AOC_DAY" "$AOC_INPUT" --timings --repeat "$3"
    "$AOC_PYTHON" -m "$AOC_MODULE" "$AOC_INPUT" --timings --repeat "$3"
    hyperfine --shell=bash --warmup 3 --runs "$3" \
        --command-name Rust '"target/release/$AOC_DAY" "$AOC_INPUT"' \
        --command-name Python '"$AOC_PYTHON" -m "$AOC_MODULE" "$AOC_INPUT"'
