"""Day 2: measure travel along repeating colored waypoints."""
# https://adventofcode.com/2026/day/2
#
# Part 1 is a simulation on a cycle: follow the instructions one at a time on
# a track whose positions wrap around (modular arithmetic, like the hours on a
# clock). Part 2 turns into a greedy algorithm, where the answer is built by
# always taking the best available next step.
# https://en.wikipedia.org/wiki/Modular_arithmetic
# https://en.wikipedia.org/wiki/Greedy_algorithm
#
# Cost: part 1 takes one step per waypoint walked, so its work grows with the
# distance travelled. Part 2 only counts the instructions by color: one pass.

from collections import Counter
from enum import IntEnum
from itertools import chain, cycle
from typing import TypeAlias

from lib import run

# Each day's problem has three general steps:
# read(path) -> text
# parse(text) -> Data type
# solve(Data type) -> Answer type
Data: TypeAlias = list["Color"]
Answer: TypeAlias = int


# The six waypoint colors in track order. Each number is the color's position
# on the track.
class Color(IntEnum):
    RED = 0
    ORANGE = 1
    YELLOW = 2
    GREEN = 3
    BLUE = 4
    VIOLET = 5


def forward_distance(source: Color, destination: Color) -> int:
    """How many steps forward along the track from one color to another."""
    start_position = source.value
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


# Turn file text into the sequence of colors the robot should visit.
def parse(text: str) -> Data:
    return [COLORS_BY_LETTER[letter] for letter in text.strip()]


# Follow the instructions in their original order and total the distance.
def part1(program: Data) -> Answer:
    waypoints = cycle(Color)
    next(waypoints)  # The robot starts on the first red waypoint.

    total_distance = 0
    for destination in program:
        # Walk forward until we reach the requested color.
        for waypoint in waypoints:
            total_distance += 1
            if waypoint == destination:
                break
    return total_distance


# Rearrange instructions by always choosing the furthest available next waypoint.
def part2(program: Data) -> Answer:
    # Forget the original order: put the instructions in a bag, counted by color.
    # For example, "rybryb" gives us two reds, two yellows, and two blues.
    bag = Counter(program)

    # Repeating a color gives the longest move: a full lap of six steps.
    # Use up that color, then switch to the furthest available color.
    # Each group adds the distance to reach it, plus six per remaining instruction.
    # Starting at red, this visits red first, then the other colors in reverse order.
    greedy_order = chain(
        (Color.RED,), (color for color in reversed(Color) if color != Color.RED)
    )

    current_color = Color.RED
    total_distance = 0
    for color in greedy_order:
        instruction_count = bag[color]
        if instruction_count == 0:
            continue  # Skip colors with no instructions.

        # Reach this color, then use its remaining instructions for full laps.
        distance_to_color = forward_distance(current_color, color)
        repeat_distance = (instruction_count - 1) * len(Color)
        total_distance += distance_to_color + repeat_distance
        current_color = color

    return total_distance


def main() -> None:
    run("data/day02.txt", parse, part1, part2)


if __name__ == "__main__":
    main()
else:
    import unittest

    class Day02Samples(unittest.TestCase):
        def test_part1_sample(self) -> None:
            text = "obbvb"
            data = parse(text)
            answer = part1(data)
            self.assertEqual(answer, 16)

        def test_part1_additional_examples(self) -> None:
            for program, expected in [("roygbv", 11), ("vbgyor", 30), ("vvvvvv", 35)]:
                with self.subTest(program=program):
                    data = parse(program)
                    answer = part1(data)
                    self.assertEqual(answer, expected)

        def test_part2_sample(self) -> None:
            text = "rybryb"
            data = parse(text)
            answer = part2(data)
            self.assertEqual(answer, 32)

        def test_part2_additional_examples(self) -> None:
            examples = [
                ("vrvbvg", 33),
                ("groovyyoyo", 55),
                ("roygbvroygbvroygbv", 103),
            ]
            for program, expected in examples:
                with self.subTest(program=program):
                    data = parse(program)
                    answer = part2(data)
                    self.assertEqual(answer, expected)
