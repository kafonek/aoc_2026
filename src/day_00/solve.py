"""Practice problem: sum the numbers, then count the positive numbers."""

import argparse
from pathlib import Path


def parse(text: str) -> list[int]:
    return [int(token) for token in text.split()]


def part1(numbers: list[int]) -> int:
    total = 0
    for number in numbers:
        total += number
    return total


def part2(numbers: list[int]) -> int:
    positive_count = 0
    for number in numbers:
        if number > 0:
            positive_count += 1
    return positive_count


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "input_path", type=Path, nargs="?",
        default=Path(__file__).with_name("example.txt"),
    )
    args = parser.parse_args()
    numbers = parse(args.input_path.read_text())
    print(f"Part 1: {part1(numbers)}")
    print(f"Part 2: {part2(numbers)}")


if __name__ == "__main__":
    main()
