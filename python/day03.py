"""Day 3: count squares at any rotation with a tree at each corner."""
# https://adventofcode.com/2026/day/3

from typing import TypeAlias

from grid import Cell, Grid, Vector
from lib import run

# Each day's problem has three general steps:
# read(path) -> bytes
# parse(bytes) -> Data type
# solve(Data type) -> Answer type
Data: TypeAlias = Grid[bool]
Answer: TypeAlias = int


def forms_tree_square(grid: Data, start: Cell[bool], side: Vector) -> bool:
    """Check all four tree corners clockwise from a cell in this grid."""
    if side.dx == 0 and side.dy == 0:
        return False  # A zero-length side is not a square.
    if not start.value:
        return False
    second = grid.offset(start.point, side)
    if second is None or not second.value:
        return False

    turned_side = side.rotate(90)
    third = grid.offset(second.point, turned_side)
    if third is None or not third.value:
        return False

    fourth = grid.offset(start.point, turned_side)
    if fourth is None or not fourth.value:
        return False

    return True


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
    return Grid(data)


def part1(grid: Data) -> Answer:
    trees = [cell for cell in grid if cell.value]
    squares = 0
    for index, start in enumerate(trees):
        for neighbor_index in range(index + 1, len(trees)):
            neighbor = trees[neighbor_index]
            # Later trees on this row are to the right; stop when the row ends.
            if neighbor.point.y != start.point.y:
                break
            side = Vector.between(start.point, neighbor.point)
            if forms_tree_square(grid, start, side):
                squares += 1
    return squares


def part2(grid: Data) -> Answer:
    trees = [cell for cell in grid if cell.value]
    squares = 0
    for index, start in enumerate(trees):
        for neighbor_index in range(index + 1, len(trees)):
            neighbor = trees[neighbor_index]
            # Later trees are on this row or below. Only keep those to the right.
            # Building clockwise from these sides counts each square once.
            if neighbor.point.x <= start.point.x:
                continue
            side = Vector.between(start.point, neighbor.point)
            if forms_tree_square(grid, start, side):
                squares += 1
    return squares


def main() -> None:
    run("data/day03.txt", parse, part1, part2)


if __name__ == "__main__":
    main()
