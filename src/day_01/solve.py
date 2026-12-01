"""Day 1: multiply the three most frequent container IDs."""

import argparse
from pathlib import Path


def parse(text: str) -> list[int]:
    ids = [int(token) for token in text.split()]
    if any(id < 0 or id > 2**32 - 1 for id in ids):
        raise ValueError("IDs must fit in an unsigned 32-bit integer")
    return ids


def part1(ids: list[int]) -> int:
    counts: dict[int, int] = {}
    for id in ids:
        counts[id] = counts.get(id, 0) + 1

    if len(counts) < 3:
        raise ValueError("expected at least three distinct IDs")

    # Most frequent first; smaller ID first if counts tie.
    ranked_ids = sorted(counts.items(), key=lambda item: (-item[1], item[0]))

    product = 1
    for id, _ in ranked_ids[:3]:
        product *= id
    return product


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "input_path", type=Path, nargs="?",
        default=Path(__file__).with_name("sample_01.txt"),
    )
    args = parser.parse_args()
    ids = parse(args.input_path.read_text())
    print(f"Part 1: {part1(ids)}")


if __name__ == "__main__":
    main()
