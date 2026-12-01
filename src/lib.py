"""Shared input and output; each day supplies parsing and solving."""

import argparse
import os
from pathlib import Path
from typing import Callable, TypeVar

from src.telemetry import configure_tracing, tracer


Data = TypeVar("Data")


def run(
    default_path: Path,
    parse: Callable[[str], Data],
    solve: Callable[[Data], tuple[int, int]],
) -> None:
    configure_tracing()
    parser = argparse.ArgumentParser()
    parser.add_argument("input_path", type=Path, nargs="?",
                        default=Path(os.environ.get("AOC_INPUT", default_path)))
    args = parser.parse_args()

    with tracer.start_as_current_span("run", attributes={"language": "python"}):
        with tracer.start_as_current_span("read", attributes={"path": str(args.input_path)}):
            raw_bytes = args.input_path.read_bytes()
        with tracer.start_as_current_span("parse", attributes={"input_bytes": len(raw_bytes)}):
            text = raw_bytes.decode("utf-8")
            data = parse(text)
        with tracer.start_as_current_span("solve"):
            answers = solve(data)

    print(f"Part 1: {answers[0]}")
    print(f"Part 2: {answers[1]}")
