"""Day 1: multiply the three most and least frequent container IDs."""

from collections import Counter
from typing import TypeAlias

from lib import run


Data: TypeAlias = list[int]
Answer: TypeAlias = int


def parse(raw_bytes: bytes) -> Data:
    text = raw_bytes.decode("utf-8")
    return [int(token) for token in text.split()]


def part1(ids: Data) -> Answer:
    counts = Counter(ids)
    # Most frequent first; smaller ID first if counts tie.
    ranked_ids = sorted(counts.items(), key=lambda item: (-item[1], item[0]))
    return multiply_first_three(ranked_ids)


def part2(ids: Data) -> Answer:
    counts = Counter(ids)
    # Least frequent first; smaller ID first if counts tie.
    ranked_ids = sorted(counts.items(), key=lambda item: (item[1], item[0]))
    return multiply_first_three(ranked_ids)


def multiply_first_three(ranked_ids: list[tuple[int, int]]) -> Answer:
    if len(ranked_ids) < 3:
        raise ValueError("expected at least three distinct IDs")

    product = 1
    for id, _ in ranked_ids[:3]:
        product *= id
    return product


def main() -> None:
    run("data/samples/day01.txt", parse, part1, part2)


if __name__ == "__main__":
    main()
