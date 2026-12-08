"""Day 1: count how often container IDs appear."""
# https://adventofcode.com/2026/day/1
#
# The core challenge of this problem is aggregation: group equal items, count
# each group, then rank the groups by count to pick the top or bottom few.
# A collection that remembers how many times each item appears is called a
# multiset, or bag; Counter is one.
# https://en.wikipedia.org/wiki/Multiset
#
# Cost: counting is one pass over the IDs. Sorting is the slower step, but it
# only sorts each distinct ID once, however often that ID appears.

from collections import Counter
from typing import TypeAlias

from lib import run

# Each day's problem has three general steps:
# read(path) -> text
# parse(text) -> Data type
# solve(Data type) -> Answer type
Data: TypeAlias = list[int]
Answer: TypeAlias = int


def product_of_first_three(ranked: list[tuple[int, int]]) -> Answer:
    """Multiply the IDs of the first three (ID, count) pairs."""
    product = 1
    for id, _ in ranked[:3]:
        product *= id
    return product


# Turn file text into a list of integer IDs.
def parse(text: str) -> Data:
    return [int(token) for token in text.split()]


# Multiply the three most common IDs.
def part1(ids: Data) -> Answer:
    counts = Counter(ids)
    # Most frequent first; smaller ID first if counts tie.
    ranked = sorted(counts.items(), key=lambda item: (-item[1], item[0]))
    return product_of_first_three(ranked)


# Multiply the three least common IDs.
def part2(ids: Data) -> Answer:
    counts = Counter(ids)
    # Least frequent first; smaller ID first if counts tie.
    ranked = sorted(counts.items(), key=lambda item: (item[1], item[0]))
    return product_of_first_three(ranked)


def main() -> None:
    run("data/day01.txt", parse, part1, part2)


if __name__ == "__main__":
    main()
else:
    import unittest

    SAMPLE = """\
57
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

    class Day01Samples(unittest.TestCase):
        def test_part1_sample(self) -> None:
            data = parse(SAMPLE)
            answer = part1(data)
            self.assertEqual(answer, 186276)

        def test_part2_sample(self) -> None:
            data = parse(SAMPLE)
            answer = part2(data)
            self.assertEqual(answer, 193050)
