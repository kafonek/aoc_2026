"""Day 2: follow repeating colored waypoints and count the distance traveled."""

from collections import Counter
from enum import IntEnum
from functools import cache
from itertools import cycle
from typing import TypeAlias

from lib import run


class Color(IntEnum):
    RED = 0
    ORANGE = 1
    YELLOW = 2
    GREEN = 3
    BLUE = 4
    VIOLET = 5

    # Remember each pair's distance after its first use.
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
# The original instructions, in the order they appear in the file.
Data: TypeAlias = list[Color]
Answer: TypeAlias = int


# Turn file bytes into the sequence of colors the robot should visit.
def parse(raw_bytes: bytes) -> Data:
    text = raw_bytes.decode("utf-8")
    return [COLORS_BY_LETTER[letter] for letter in text.strip()]


def part1(program: Data) -> Answer:
    waypoints = cycle(Color)
    next(waypoints)  # The robot starts on the first red waypoint.

    distance = 0
    for destination in program:
        # Walk forward until we reach the requested color.
        for waypoint in waypoints:
            distance += 1
            if waypoint == destination:
                break
    return distance


def part2(program: Data) -> Answer:
    # Forget the original order: put the instructions in a bag, counted by color.
    # For example, "rybryb" gives us two reds, two yellows, and two blues.
    bag = Counter(program)

    # Use color groups in greedy order: red, violet, blue, green, yellow, orange.
    # Skipping absent colors preserves that order around the cycle.
    color_groups = sorted(bag, key=Color.RED.forward_distance_to, reverse=True)

    current_color = Color.RED
    total_distance = 0
    for color in color_groups:
        instruction_count = bag[color]

        # Reach this color, then use its remaining instructions for full laps.
        total_distance += current_color.forward_distance_to(color)
        total_distance += (instruction_count - 1) * len(Color)
        current_color = color

    return total_distance


def main() -> None:
    run("data/samples/day02.txt", parse, part1, part2)


if __name__ == "__main__":
    main()
