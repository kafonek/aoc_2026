# Just names the recipes and their defaults; the indented scripts are Bash.
# Pass recipe arguments to Bash as $1, $2, etc., preserving spaces in paths.
set positional-arguments

# Run both languages with tracing; Rust always uses an optimized release build.
run day=env("AOC_DAY", "day01") sample="":
    #!/usr/bin/env bash
    set -euo pipefail
    # Show spans by default; AOC_TRACE=0 just run disables them.
    export AOC_TRACE="${AOC_TRACE:-1}"
    # Only the default real input or --sample is supported.
    case "$2" in
        "") input="data/real/$1.txt" ;;
        --sample) input="data/samples/$1.txt" ;;
        *) echo "Expected --sample or no flag" >&2; exit 1 ;;
    esac
    # Equivalent to: cargo run --manifest-path rust/Cargo.toml --release --bin day01 -- <input>
    echo "Rust:"
    cargo run --manifest-path rust/Cargo.toml --quiet --release --bin "$1" -- "$input"
    # Equivalent to: uv run --project python python/day01.py <input>
    echo
    echo "Python:"
    uv run --project python "python/$1.py" "$input"

# Compare whole-process runtime and memory with Hyperfine.
bench day=env("AOC_DAY", "day01") *options:
    #!/usr/bin/env bash
    set -euo pipefail
    # Always disable span recording/export during benchmarks.
    export AOC_TRACE=0
    command -v hyperfine >/dev/null || { echo "Install Hyperfine: see README.md" >&2; exit 1; }
    day="$1"
    input="data/real/$day.txt"
    runs=10
    shift
    # Accept named options in either order after the day.
    while [[ $# -gt 0 ]]; do
        case "$1" in
            --sample) input="data/samples/$day.txt"; shift ;;
            --runs)
                if [[ $# -lt 2 || ! "$2" =~ ^[1-9][0-9]*$ ]]; then
                    echo "--runs requires a positive integer" >&2
                    exit 1
                fi
                runs="$2"
                shift 2
                ;;
            *) echo "Unknown option: $1 (expected --sample or --runs N)" >&2; exit 1 ;;
        esac
    done
    script="python/$day.py"
    # Build and locate Python before timing; benchmark the executables directly.
    cargo build --manifest-path rust/Cargo.toml --release --target-dir rust/target --bin "$day"
    python=$(uv run --project python python -c 'import sys; print(sys.executable)')
    # Hyperfine parses command strings even without a shell. Preserve spaces/quotes.
    quote_command() {
        "$python" -c 'import shlex, sys; print(shlex.join(sys.argv[1:]))' "$@"
    }
    rust_command=$(quote_command "rust/target/release/$day" "$input")
    python_command=$(quote_command "$python" "$script" "$input")
    hyperfine --shell=none --warmup 3 --runs "$runs" \
        --command-name Rust "$rust_command" \
        --command-name Python "$python_command"
