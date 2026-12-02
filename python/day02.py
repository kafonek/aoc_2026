"""Day 2: follow repeating colored waypoints and count the distance traveled."""

from typing import TypeAlias

from lib import input_path, read_file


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


def main() -> None:
    # Use a direct pipeline while only Part 1 is available.
    path = input_path("data/samples/day02.txt")
    data = parse(read_file(path))
    print(f"Part 1: {part1(data)}")


if __name__ == "__main__":
    main()
