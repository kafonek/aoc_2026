"""Day 3: find squares in a grid."""
# https://adventofcode.com/2026/day/3
#
# At heart this is a geometry problem on a set of points. Rather than testing
# every group of four points, pick two as one side of a square and work out
# where the other two corners would have to be (turn the side 90 degrees),
# then check whether those positions hold trees. Turning a step (dx, dy) by
# 90 degrees gives (-dy, dx), which is a rotation matrix written out by hand.
# https://en.wikipedia.org/wiki/Rotation_matrix
#
# Cost: we look at pairs of trees, so twice as many trees means about four
# times the work. Checking every group of four would grow far faster.

from typing import TypeAlias

from grid import Cell, Grid, Vector
from lib import run

# Each day's problem has three general steps:
# read(path) -> text
# parse(text) -> Data type
# solve(Data type) -> Answer type
Data: TypeAlias = Grid[bool]
Answer: TypeAlias = int


def forms_tree_square(grid: Data, start: Cell[bool], side: Vector) -> bool:
    """Is there a square of trees whose first side runs from start along side?

    Build the remaining corners clockwise (turn the side 90 degrees), stopping
    early if a corner is outside the grid or is not a # (tree).
    """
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


# Turn file text into a grid: True for # (tree), False for . (ground).
def parse(text: str) -> Data:
    data = []
    for line in text.splitlines():
        row = []
        for cell in line:
            if cell not in "#.":
                raise ValueError(f"Unexpected map character: {cell}")
            row.append(cell == "#")
        data.append(row)
    return Grid(data)


# Count tree-corner squares with horizontal and vertical sides.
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


# Include tree-corner squares tilted at any angle.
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
else:
    import unittest

    class Day03Samples(unittest.TestCase):
        def test_part1_sample(self) -> None:
            text = """\
#####
#####
#####
#####
#####"""
            data = parse(text)
            answer = part1(data)
            self.assertEqual(answer, 30)

        def test_part1_additional_examples(self) -> None:
            examples = [
                (
                    """\
#...#
.....
.....
.....
#...#""",
                    1,
                ),
                (
                    """\
.#..#
.....
.....
.#..#
.....""",
                    1,
                ),
                (
                    """\
.....
.....
.##..
.##..
.....""",
                    1,
                ),
                (
                    """\
#.###
.##.#
##.##
.#.#.
.##.#""",
                    1,
                ),
                (
                    """\
#..#
.##.
.##.
#..#""",
                    2,
                ),
                (
                    """\
#...#
.....
..#.#
.....
#.#.#""",
                    2,
                ),
                (
                    """\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#""",
                    2,
                ),
                (
                    """\
.##..
.##.#
.....
#.##.
..##.""",
                    2,
                ),
                (
                    """\
#.#.#
.....
#.#.#
.....
#.#.#""",
                    5,
                ),
            ]
            for text, expected in examples:
                with self.subTest(map=text):
                    data = parse(text)
                    answer = part1(data)
                    self.assertEqual(answer, expected)

        def test_part2_sample(self) -> None:
            text = """\
#######
#######
#######
#######
#######
#######
#######"""
            data = parse(text)
            answer = part2(data)
            self.assertEqual(answer, 196)

        def test_part2_additional_examples(self) -> None:
            examples = [
                (
                    """\
#...#
.....
.....
.....
#...#""",
                    1,
                ),
                (
                    """\
#.###
.##.#
##.##
.#.#.
.##.#""",
                    5,
                ),
                (
                    """\
.#...
....#
.....
#....
...#.""",
                    1,
                ),
                (
                    """\
..#..
.....
#...#
.....
..#..""",
                    1,
                ),
                (
                    """\
....#..
.......
#......
.......
......#
.......
..#....""",
                    1,
                ),
                (
                    """\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#""",
                    6,
                ),
                (
                    """\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..""",
                    6,
                ),
            ]
            for text, expected in examples:
                with self.subTest(map=text):
                    data = parse(text)
                    answer = part2(data)
                    self.assertEqual(answer, expected)
