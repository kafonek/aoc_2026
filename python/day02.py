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


def part1(program: Data) -> Answer:
    current = 0  # Start at red.
    distance = 0
    for next_color in program:
        # Wrap around the six colors when the next color is behind us.
        steps = (next_color + len(COLORS) - current) % len(COLORS)
        if steps == 0:
            steps = len(COLORS)  # The next matching waypoint is a full cycle away.
        distance += steps
        current = next_color
    return distance


def part2(program: Data) -> Answer:
    # Each index holds the number of instructions left for that color.
    counts = [0] * len(COLORS)
    for color in program:
        counts[color] += 1

    current = 0  # Start at red.
    distance = 0
    for _ in program:
        # Try the longest move first, consuming one available instruction.
        for steps in range(len(COLORS), 0, -1):
            next_color = (current + steps) % len(COLORS)
            if counts[next_color] > 0:
                counts[next_color] -= 1
                distance += steps
                current = next_color
                break
    return distance


def main() -> None:
    run("data/samples/day02.txt", parse, part1, part2)


if __name__ == "__main__":
    main()
