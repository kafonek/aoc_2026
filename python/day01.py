"""Day 1: multiply the three most and least frequent container IDs."""

from typing import TypeAlias

from lib import run


Data: TypeAlias = list[int]
Answer: TypeAlias = int


def parse(raw_bytes: bytes) -> Data:
    text = raw_bytes.decode("utf-8")
    ids = [int(token) for token in text.split()]
    if any(id < 0 or id > 2**32 - 1 for id in ids):
        raise ValueError("IDs must fit in an unsigned 32-bit integer")
    return ids


def count_ids(ids: Data) -> dict[int, int]:
    counts: dict[int, int] = {}
    for id in ids:
        counts[id] = counts.get(id, 0) + 1

    return counts


def part1(ids: Data) -> Answer:
    counts = count_ids(ids)
    # Most frequent first; smaller ID first if counts tie.
    ranked_ids = sorted(counts.items(), key=lambda item: (-item[1], item[0]))
    return multiply_first_three(ranked_ids)


def part2(ids: Data) -> Answer:
    counts = count_ids(ids)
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
