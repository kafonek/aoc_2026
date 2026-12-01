"""Shared input, output, and phase timing; each day supplies parsing and solving."""

import argparse
import os
from pathlib import Path
from time import perf_counter
from typing import Callable, TypeVar


Data = TypeVar("Data")


def run(
    default_path: Path,
    parse: Callable[[str], Data],
    solve: Callable[[Data], tuple[int, int]],
) -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("input_path", type=Path, nargs="?",
                        default=Path(os.environ.get("AOC_INPUT", default_path)))
    parser.add_argument("--timings", action="store_true")
    parser.add_argument("--repeat", type=int, default=1)
    args = parser.parse_args()
    if args.repeat < 1:
        parser.error("repeat count must be positive")

    elapsed = [0.0] * 4
    answers = (0, 0)
    for _ in range(args.repeat):
        start = perf_counter()
        raw_bytes = args.input_path.read_bytes()
        after_read = perf_counter()
        text = raw_bytes.decode("utf-8")
        data = parse(text)
        after_parse = perf_counter()
        answers = solve(data)
        after_solve = perf_counter()
        elapsed[0] += after_read - start
        elapsed[1] += after_parse - after_read
        elapsed[2] += after_solve - after_parse
        elapsed[3] += after_solve - start
        # Drop previous input outside the next iteration's measured interval.
        del raw_bytes, text, data

    print(f"Part 1: {answers[0]}")
    print(f"Part 2: {answers[1]}")
    if args.timings:
        print(f"Python phase means ({args.repeat} runs; milliseconds):")
        labels = ["Read bytes", "Decode + parse", "Solve both parts", "In-process total"]
        for label, seconds in zip(labels, elapsed):
            print(f"  {label}: {seconds * 1000 / args.repeat:.6f}")
