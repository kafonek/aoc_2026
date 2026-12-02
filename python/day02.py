"""Day 2: follow repeating colored waypoints and count the distance traveled."""

from collections import Counter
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
# The original instructions, in the order they appear in the file.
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
    # Forget the original order: put the instructions in a bag, counted by color.
    # For example, "rybryb" gives us two reds, two yellows, and two blues.
    bag = Counter(program)

    current_color = Color.RED
    total_distance = 0

    while bag:
        # Which colors can we still ask the robot to visit?
        available_colors = bag.keys()

        # Pick the instruction that moves the robot furthest on this move.
        chosen_color = max(available_colors, key=current_color.forward_distance_to)

        # Use up one instruction and move to the next waypoint of that color.
        bag[chosen_color] -= 1
        if bag[chosen_color] == 0:
            del bag[chosen_color]
        total_distance += current_color.forward_distance_to(chosen_color)
        current_color = chosen_color

    return total_distance


def main() -> None:
    run("data/samples/day02.txt", parse, part1, part2)


if __name__ == "__main__":
    main()
