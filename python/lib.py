"""Shared input and output; each day supplies parsing and solving."""

import argparse
import os
from pathlib import Path
from typing import Callable, TypeVar

from telemetry import configure_tracing


Data = TypeVar("Data")


def read_file(path: Path) -> bytes:
    return path.read_bytes()


# Print both answers; with tracing enabled, time reading, parsing, and solving separately.
def run(
    default_path: str,
    parse: Callable[[bytes], Data],
    part1: Callable[[Data], int],
    part2: Callable[[Data], int],
) -> None:
    span = configure_tracing()
    path = input_path(default_path)

    with span("run"):
        with span("read"):
            raw_bytes = read_file(path)
        with span("parse"):
            data = parse(raw_bytes)
        with span("solve"):
            with span("part1"):
                answer1 = part1(data)
            with span("part2"):
                answer2 = part2(data)

    print(f"Part 1: {answer1}")
    print(f"Part 2: {answer2}")


def input_path(default_path: str) -> Path:
    sample_path = Path(__file__).resolve().parents[1] / default_path
    parser = argparse.ArgumentParser()
    parser.add_argument("input_path", type=Path, nargs="?",
                        default=Path(os.environ.get("AOC_INPUT", sample_path)))
    return parser.parse_args().input_path
