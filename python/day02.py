"""Day 2: follow repeating colored waypoints and count the distance traveled."""

from enum import IntEnum
from functools import cache
from typing import TypeAlias

from lib import run


class Color(IntEnum):
    RED = 0
    ORANGE = 1
    YELLOW = 2
    GREEN = 3
    BLUE = 4
    VIOLET = 5

    # Remember each pair's distance after its first use, across both parts.
    @cache
    def forward_distance_to(self, destination: "Color") -> int:
        start_position = self.value
        end_position = destination.value
        if end_position > start_position:
            return end_position - start_position
        # Always move forward, even when asked for the current color.
        return len(Color) - start_position + end_position


COLORS_BY_LETTER = {
    "r": Color.RED,
    "o": Color.ORANGE,
    "y": Color.YELLOW,
    "g": Color.GREEN,
    "b": Color.BLUE,
    "v": Color.VIOLET,
}
Data: TypeAlias = list[Color]
Answer: TypeAlias = int


# Turn file bytes into the sequence of colors the robot should visit.
def parse(raw_bytes: bytes) -> Data:
    text = raw_bytes.decode("utf-8")
    return [COLORS_BY_LETTER[letter] for letter in text.strip()]


def part1(program: Data) -> Answer:
    current = Color.RED
    distance = 0
    for destination in program:
        distance += current.forward_distance_to(destination)
        current = destination
    return distance


def part2(program: Data) -> Answer:
    # Count how many times we can still ask for each color.
    counts = [0] * len(Color)
    for color in program:
        counts[color] += 1

    current = Color.RED
    distance = 0
    for _ in program:
        # Choose the color that takes us furthest among those still available.
        destination = current
        longest_distance = 0
        for color in Color:
            if counts[color] == 0:
                continue
            steps = current.forward_distance_to(color)
            if steps > longest_distance:
                destination = color
                longest_distance = steps

        # Use that instruction and move the robot.
        counts[destination] -= 1
        distance += longest_distance
        current = destination
    return distance


def main() -> None:
    run("data/samples/day02.txt", parse, part1, part2)


if __name__ == "__main__":
    main()
