"""Shared input and output; each day supplies parsing and solving."""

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
    args = parser.parse_args()

    start = perf_counter()
    raw_bytes = args.input_path.read_bytes()
    after_read = perf_counter()
    text = raw_bytes.decode("utf-8")
    data = parse(text)
    after_parse = perf_counter()
    answers = solve(data)
    after_solve = perf_counter()

    print(f"Part 1: {answers[0]}")
    print(f"Part 2: {answers[1]}")
    print(f"Read bytes: {(after_read - start) * 1000:.3f} ms")
    print(f"Decode + parse: {(after_parse - after_read) * 1000:.3f} ms")
    print(f"Solve both parts: {(after_solve - after_parse) * 1000:.3f} ms")
    print(f"Read-to-answer total: {(after_solve - start) * 1000:.3f} ms")
