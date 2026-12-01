"""Shared input and output; each day supplies parsing and solving."""

import argparse
import os
from pathlib import Path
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

    raw_bytes = args.input_path.read_bytes()
    text = raw_bytes.decode("utf-8")
    data = parse(text)
    answers = solve(data)

    print(f"Part 1: {answers[0]}")
    print(f"Part 2: {answers[1]}")
