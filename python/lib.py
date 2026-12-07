"""Shared input and output; each day supplies parsing and solving."""

from pathlib import Path
from typing import Callable, TypeVar

from tracing import configure_tracing

Data = TypeVar("Data")
# Whatever both parts return: a number on most days, text when the answer is not a number.
Answer = TypeVar("Answer", int, str)


def read_file(path: Path) -> str:
    return path.read_text(encoding="utf-8")


# Print both answers; with tracing enabled, time reading, parsing, and solving separately.
def run(
    input_path: str,
    parse: Callable[[str], Data],
    part1: Callable[[Data], Answer],
    part2: Callable[[Data], Answer],
) -> None:
    span = configure_tracing()
    path = Path(__file__).resolve().parents[1] / input_path

    with span("run"):
        with span("read"):
            text = read_file(path)
        with span("parse"):
            data = parse(text)
        with span("solve"):
            with span("part1"):
                answer1 = part1(data)
            with span("part2"):
                answer2 = part2(data)

    print(f"Part 1: {answer1}")
    print(f"Part 2: {answer2}")
