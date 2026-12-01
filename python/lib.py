"""Shared input and output; each day supplies parsing and solving."""

import argparse
import os
from pathlib import Path
from typing import Callable, TypeVar

from telemetry import configure_tracing, tracer


Data = TypeVar("Data")


def read_file(path: Path) -> bytes:
    return path.read_bytes()


def run(
    default_path: str,
    parse: Callable[[bytes], Data],
    part1: Callable[[Data], int],
    part2: Callable[[Data], int],
) -> None:
    configure_tracing()
    sample_path = Path(__file__).resolve().parents[1] / default_path
    parser = argparse.ArgumentParser()
    parser.add_argument("input_path", type=Path, nargs="?",
                        default=Path(os.environ.get("AOC_INPUT", sample_path)))
    args = parser.parse_args()

    with tracer.start_as_current_span("run", attributes={"language": "python"}):
        with tracer.start_as_current_span("read", attributes={"path": str(args.input_path)}):
            raw_bytes = read_file(args.input_path)
        with tracer.start_as_current_span("parse", attributes={"input_bytes": len(raw_bytes)}):
            data = parse(raw_bytes)
        with tracer.start_as_current_span("solve"):
            with tracer.start_as_current_span("part1"):
                answer1 = part1(data)
            with tracer.start_as_current_span("part2"):
                answer2 = part2(data)

    print(f"Part 1: {answer1}")
    print(f"Part 2: {answer2}")
