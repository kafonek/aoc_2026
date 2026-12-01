"""Run paired solutions, or compare their whole-program wall-clock times."""

import argparse
import json
import platform
import re
import statistics
import subprocess
import sys
import time
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]


def build_rust(day: str, release: bool) -> str:
    command = ["cargo", "build", "--bin", day, "--message-format=json"]
    if release:
        command.append("--release")
    result = subprocess.run(command, cwd=ROOT, check=True, capture_output=True, text=True)
    # Cargo reports the actual executable path, even with a custom target directory.
    for line in result.stdout.splitlines():
        message = json.loads(line)
        if message.get("reason") == "compiler-artifact" and message.get("executable"):
            return message["executable"]
    raise RuntimeError("Cargo did not report an executable")


def execute(command: list[str]) -> tuple[str, float]:
    start = time.perf_counter()
    result = subprocess.run(command, cwd=ROOT, check=True, capture_output=True, text=True)
    elapsed = time.perf_counter() - start
    return result.stdout.strip(), elapsed


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=["run", "bench"])
    parser.add_argument("day", help="day00, day01, ...")
    parser.add_argument("input", nargs="?", default="")
    parser.add_argument("--repeats", type=int, default=10)
    args = parser.parse_args()
    if not re.fullmatch(r"day[0-9]{2}", args.day):
        parser.error("day must have the form day01")
    if args.repeats < 1:
        parser.error("repeats must be at least 1")

    directory = ROOT / "src" / f"day_{args.day[3:]}"
    if not (directory / "solve.py").is_file() or not (directory / "solve.rs").is_file():
        parser.error(f"{args.day} has no paired solutions yet")
    default_input = directory / ("example.txt" if args.day == "day00" else "data.txt")
    input_path = Path(args.input).resolve() if args.input else default_input
    if not input_path.is_file():
        parser.error(f"input file not found: {input_path}")

    benchmarking = args.mode == "bench"
    executable = build_rust(args.day, release=benchmarking)
    commands = {
        "Rust": [executable, str(input_path)],
        "Python": [sys.executable, str(directory / "solve.py"), str(input_path)],
    }
    expected = None
    # These initial runs also warm up each program before benchmark measurements.
    for language, command in commands.items():
        output, _ = execute(command)
        print(f"{language}:\n{output}", flush=True)
        if expected is not None and output != expected:
            raise RuntimeError("Rust and Python outputs differ")
        expected = output
    if not benchmarking:
        return

    print(f"\n{platform.platform()} ({platform.machine()})")
    print(subprocess.check_output(["rustc", "--version"], text=True).strip())
    print(f"Python {platform.python_version()}")
    print(f"Input: {input_path} ({input_path.stat().st_size} bytes)")
    print(f"Release Rust; {args.repeats} runs each after one warm-up.")
    print("Includes process startup, input reading, parsing, solving, and captured output.")
    print("Excludes compilation, uv startup, and environment setup.")

    samples: dict[str, list[float]] = {language: [] for language in commands}
    for repetition in range(args.repeats):
        # Alternate ordering so one language does not always run first.
        order = list(commands) if repetition % 2 == 0 else list(reversed(commands))
        for language in order:
            output, elapsed = execute(commands[language])
            if output != expected:
                raise RuntimeError(f"{language} output changed during benchmarking")
            samples[language].append(elapsed)
    for language, times in samples.items():
        print(f"{language}: median {statistics.median(times) * 1000:.3f} ms "
              f"(min {min(times) * 1000:.3f}, max {max(times) * 1000:.3f})")


if __name__ == "__main__":
    try:
        main()
    except subprocess.CalledProcessError as error:
        print(error.stderr or str(error), file=sys.stderr)
        sys.exit(1)
    except (OSError, RuntimeError) as error:
        print(error, file=sys.stderr)
        sys.exit(1)
