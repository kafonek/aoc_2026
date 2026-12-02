"""Day 2: follow repeating colored waypoints and count the distance traveled."""

from typing import TypeAlias

from lib import run


COLORS = "roygbv"
Data: TypeAlias = list[int]
Answer: TypeAlias = int


# Turn file bytes into color positions: red is 0, orange is 1, and so on.
def parse(raw_bytes: bytes) -> Data:
    text = raw_bytes.decode("utf-8")
    return [COLORS.index(color) for color in text.strip()]


# The robot always moves forward, even when asked for its current color.
def forward_distance(current: int, destination: int) -> int:
    if destination > current:
        return destination - current
    return len(COLORS) - current + destination


def part1(program: Data) -> Answer:
    current = 0  # Start at red.
    distance = 0
    for destination in program:
        distance += forward_distance(current, destination)
        current = destination
    return distance


def part2(program: Data) -> Answer:
    # Count how many times we can still ask for each color.
    counts = [0] * len(COLORS)
    for color in program:
        counts[color] += 1

    current = 0  # Start at red.
    distance = 0
    for _ in program:
        # Choose the color that takes us furthest among those still available.
        destination = current
        longest_distance = 0
        for color, remaining in enumerate(counts):
            if remaining == 0:
                continue
            steps = forward_distance(current, color)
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
