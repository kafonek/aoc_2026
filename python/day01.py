"""Day 1: count how often container IDs appear."""
# https://adventofcode.com/2026/day/1

from collections import Counter
from typing import TypeAlias

from lib import run

# Each day's problem has three general steps:
# read(path) -> bytes
# parse(bytes) -> Data type
# solve(Data type) -> Answer type
Data: TypeAlias = list[int]
Answer: TypeAlias = int


# Turn file bytes into a list of integer IDs.
def parse(raw_bytes: bytes) -> Data:
    text = raw_bytes.decode("utf-8")
    return [int(token) for token in text.split()]


# Multiply the three most common IDs.
def part1(ids: Data) -> Answer:
    counts = Counter(ids)
    # Most frequent first; smaller ID first if counts tie.
    ranked_ids = sorted(counts.items(), key=lambda item: (-item[1], item[0]))
    product = 1
    for id, _ in ranked_ids[:3]:
        product *= id
    return product


# Multiply the three least common IDs.
def part2(ids: Data) -> Answer:
    counts = Counter(ids)
    # Least frequent first; smaller ID first if counts tie.
    ranked_ids = sorted(counts.items(), key=lambda item: (item[1], item[0]))
    product = 1
    for id, _ in ranked_ids[:3]:
        product *= id
    return product


def main() -> None:
    run("data/day01.txt", parse, part1, part2)


if __name__ == "__main__":
    main()
else:
    import unittest

    class Day01Samples(unittest.TestCase):
        def test_part1_sample(self) -> None:
            raw_bytes = b"""57
    57
    55
    57
    76
    78
    57
    45
    43
    78
    43
    76
    43
    78
    57
    45
    57
    76
    43
    43
    76
    """
            data = parse(raw_bytes)
            answer = part1(data)
            self.assertEqual(answer, 186276)

        def test_part2_sample(self) -> None:
            raw_bytes = b"""57
    57
    55
    57
    76
    78
    57
    45
    43
    78
    43
    76
    43
    78
    57
    45
    57
    76
    43
    43
    76
    """
            data = parse(raw_bytes)
            answer = part2(data)
            self.assertEqual(answer, 193050)
