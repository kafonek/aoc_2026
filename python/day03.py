"""Day 3: count squares at any rotation with a tree at each corner."""
# https://adventofcode.com/2026/day/3

from typing import TypeAlias

from lib import run

# Each day's problem has three general steps:
# read(path) -> bytes
# parse(bytes) -> Data type
# solve(Data type) -> Answer type
Data: TypeAlias = list[list[bool]]
Answer: TypeAlias = int


# Turn file bytes into rows of tree locations: True for a tree, False for ground.
def parse(raw_bytes: bytes) -> Data:
    text = raw_bytes.decode("utf-8")
    data = []
    for line in text.splitlines():
        row = []
        for cell in line:
            if cell not in "#.":
                raise ValueError(f"Unexpected map character: {cell}")
            row.append(cell == "#")
        data.append(row)
    if data and any(len(row) != len(data[0]) for row in data):
        raise ValueError("Map rows must have the same width")
    return data


def part1(trees: Data) -> Answer:
    height = len(trees)
    squares = 0
    for top, row in enumerate(trees):
        for left, has_tree in enumerate(row):
            if not has_tree:
                continue
            # Each square has one top-left corner; only try sizes that fit the map.
            largest_side = min(height - top - 1, len(row) - left - 1)
            for side in range(1, largest_side + 1):
                bottom = top + side
                right = left + side
                # The inside and edges can contain anything: only corners matter.
                if trees[top][right] and trees[bottom][left] and trees[bottom][right]:
                    squares += 1
    return squares


def part2(trees: Data) -> Answer:
    tree_positions = []
    for row, cells in enumerate(trees):
        for column, has_tree in enumerate(cells):
            if has_tree:
                tree_positions.append((row, column))

    squares = 0
    for top_row, top_column in tree_positions:
        for right_row, right_column in tree_positions:
            # Start at the topmost corner (top-left for a horizontal top edge).
            # Its clockwise neighbor must be to the right, and no higher.
            if right_column <= top_column or right_row < top_row:
                continue
            across = right_column - top_column
            down = right_row - top_row

            # A quarter-turn changes "across right, down" to "down left, across down".
            # Apply that move to both ends of the first side to get the other corners.
            if down > top_column or right_row + across >= len(trees):
                continue  # The square would extend beyond the map.
            left_row = top_row + across
            left_column = top_column - down
            bottom_row = right_row + across
            bottom_column = right_column - down
            if trees[left_row][left_column] and trees[bottom_row][bottom_column]:
                squares += 1
    return squares


def main() -> None:
    run("data/day03.txt", parse, part1, part2)


if __name__ == "__main__":
    main()
