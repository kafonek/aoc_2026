"""Day 1: multiply the three most and least frequent container IDs."""

import argparse
from pathlib import Path


def parse(text: str) -> list[int]:
    ids = [int(token) for token in text.split()]
    if any(id < 0 or id > 2**32 - 1 for id in ids):
        raise ValueError("IDs must fit in an unsigned 32-bit integer")
    return ids


def count_ids(ids: list[int]) -> dict[int, int]:
    counts: dict[int, int] = {}
    for id in ids:
        counts[id] = counts.get(id, 0) + 1

    return counts


def part1(ids: list[int]) -> int:
    counts = count_ids(ids)
    # Most frequent first; smaller ID first if counts tie.
    ranked_ids = sorted(counts.items(), key=lambda item: (-item[1], item[0]))
    return multiply_first_three(ranked_ids)


def part2(ids: list[int]) -> int:
    counts = count_ids(ids)
    # Least frequent first; smaller ID first if counts tie.
    ranked_ids = sorted(counts.items(), key=lambda item: (item[1], item[0]))
    return multiply_first_three(ranked_ids)


def multiply_first_three(ranked_ids: list[tuple[int, int]]) -> int:
    if len(ranked_ids) < 3:
        raise ValueError("expected at least three distinct IDs")

    product = 1
    for id, _ in ranked_ids[:3]:
        product *= id
    return product


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "input_path", type=Path, nargs="?",
        default=Path(__file__).with_name("sample_data.txt"),
    )
    args = parser.parse_args()
    ids = parse(args.input_path.read_text())
    print(f"Part 1: {part1(ids)}")
    print(f"Part 2: {part2(ids)}")


if __name__ == "__main__":
    main()
