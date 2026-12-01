set positional-arguments

# Run both implementations (optional input path).
run day input=("src/" + replace(day, "day", "day_") + if day == "day00" { "/example.txt" } else { "/data.txt" }):
    #!/usr/bin/env bash
    set -euo pipefail
    cargo run --quiet --bin "$1" -- "$2"
    uv run "src/day_${1#day}/solve.py" "$2"

# Compare release Rust and Python with Hyperfine (optional input and run count).
bench day input=("src/" + replace(day, "day", "day_") + if day == "day00" { "/example.txt" } else { "/data.txt" }) repeats="10":
    #!/usr/bin/env bash
    set -euo pipefail
    command -v hyperfine >/dev/null || { echo "Install Hyperfine: see README.md" >&2; exit 1; }
    export AOC_DAY="$1" AOC_INPUT="$2"
    export AOC_SOLUTION="src/day_${1#day}/solve.py"
    cargo build --release --target-dir target --bin "$AOC_DAY"
    AOC_PYTHON=$(uv run python -c 'import sys; print(sys.executable)')
    export AOC_PYTHON
    rust_output=$("target/release/$AOC_DAY" "$AOC_INPUT")
    python_output=$("$AOC_PYTHON" "$AOC_SOLUTION" "$AOC_INPUT")
    if [[ "$rust_output" != "$python_output" ]]; then
        echo "Rust and Python outputs differ; skipping benchmark." >&2
        exit 1
    fi
    printf '%s\n' "$rust_output"
    hyperfine --shell=bash --warmup 3 --runs "$3" \
        --command-name Rust '"target/release/$AOC_DAY" "$AOC_INPUT"' \
        --command-name Python '"$AOC_PYTHON" "$AOC_SOLUTION" "$AOC_INPUT"'
