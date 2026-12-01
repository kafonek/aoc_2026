set positional-arguments

# Run both implementations (optional input path).
run day input="":
    uv run python scripts/run.py run "$1" "$2"

# Compare whole-program runtime (optional input path and repetition count).
bench day input="" repeats="10":
    uv run python scripts/run.py bench "$1" "$2" --repeats "$3"
