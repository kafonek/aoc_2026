"""Day 6: find the middle light of a tangled square grid of lights."""
# https://adventofcode.com/2026/day/6
#
# This is inherently a graph theory problem. The wiring is a grid, but we are
# only told which lights connect, not where they are. Breadth-first search
# measures how many wires apart two lights are, and those distances are enough
# to find the middle (the one light equally far from all four corners) and,
# in part 2, to work out every light's coordinates.
# https://en.wikipedia.org/wiki/Breadth-first_search
# https://en.wikipedia.org/wiki/Graph_center
#
# Cost: one search visits every light and wire once. Part 1 runs four searches
# (one per corner) and part 2 runs two, so the work grows in step with the grid.

from collections import deque
from typing import TypeAlias

from grid import Point, Vector
from lib import run

LightId: TypeAlias = int

# For every light, the set of lights it is wired to. Each wire is stored in
# both directions, so "1-2" lets us look up 2 from 1 and 1 from 2.
Wiring: TypeAlias = dict[LightId, set[LightId]]

# Each day's problem has three general steps:
# read(path) -> text
# parse(text) -> Data type
# solve(Data type) -> Answer type
Data: TypeAlias = Wiring
# Part 2's answer is a coordinate pair such as "12,22", so both parts answer in text.
Answer: TypeAlias = str

# Part 2: the lights that fix the grid's orientation, and where each must sit.
ANCHORS: list[tuple[LightId, Point]] = [
    (1, Point(47, 30)),
    (2, Point(29, 59)),
    (3, Point(56, 35)),
]
# Part 2: the light whose coordinates we want.
TARGET_LIGHT: LightId = 2026


def distances_from(wiring: Wiring, start: LightId) -> dict[LightId, int]:
    """Count the wires on the shortest route from start to every light.

    Breadth-first search: visit the start, then its neighbors, then their
    neighbors, so each light is first reached by a shortest route.
    """
    distances = {start: 0}
    # Lights whose neighbors still need visiting, nearest first.
    queue = deque([(start, 0)])
    while queue:
        light, distance = queue.popleft()
        for neighbor in wiring.get(light, set()):
            if neighbor not in distances:
                distances[neighbor] = distance + 1
                queue.append((neighbor, distance + 1))
    return distances


def corner_lights(wiring: Wiring) -> list[LightId] | None:
    """The four corner lights, smallest ID first; None unless there are exactly four."""
    # Only the four corners of a grid have exactly two wires.
    corners = []
    for light, neighbors in wiring.items():
        if len(neighbors) == 2:
            corners.append(light)
    if len(corners) != 4:
        return None
    # Sorting makes every run pick the same corners.
    corners.sort()
    return corners


def middle_light(wiring: Wiring) -> LightId | None:
    """The light that is the same number of wires from all four corners.

    Returns None when the wiring is not a square grid with a single middle.
    """
    corners = corner_lights(wiring)
    if corners is None:
        return None

    corner_distances = []
    for corner in corners:
        corner_distances.append(distances_from(wiring, corner))

    # Being equally far from the two top corners puts a light in the middle
    # column; equally far from a top and a bottom corner puts it in the middle
    # row. Only the middle light is equally far from all four.
    first, *others = corner_distances
    for light in wiring:
        distance = first.get(light)
        if all(distances.get(light) == distance for distances in others):
            return light
    return None


def untangled_positions(wiring: Wiring) -> dict[LightId, Point] | None:
    """Untangle the grid: give every light an (x, y) position.

    One corner goes at (0, 0) and a neighboring corner further along the x axis.
    Which corners get picked is arbitrary, so the result may still be flipped
    or rotated.
    """
    corners = corner_lights(wiring)
    if corners is None:
        return None
    origin, *other_corners = corners
    from_origin = distances_from(wiring, origin)

    # The nearest other corner is at the far end of one edge from the origin.
    # That edge becomes the x axis, and its length is the grid's width.
    if any(corner not in from_origin for corner in other_corners):
        return None
    x_corner = min(other_corners, key=lambda corner: from_origin[corner])
    width = from_origin[x_corner]
    from_x_corner = distances_from(wiring, x_corner)

    positions = {}
    for light in wiring:
        if light not in from_origin or light not in from_x_corner:
            return None
        # A light at (x, y) is x + y wires from the origin corner at (0, 0)
        # and (width - x) + y wires from the corner at (width, 0).
        # Subtracting those two facts gives x; adding them gives y.
        to_origin = from_origin[light]
        to_x_corner = from_x_corner[light]
        positions[light] = Point(
            (to_origin - to_x_corner + width) // 2,
            (to_origin + to_x_corner - width) // 2,
        )
    return positions


def reoriented(point: Point, swap_axes: bool, x_sign: int, y_sign: int) -> Point:
    """One of the eight ways to flip and rotate a square grid.

    Optionally swap the axes, then optionally mirror each axis (a sign of -1).
    """
    x, y = (point.y, point.x) if swap_axes else (point.x, point.y)
    return Point(x * x_sign, y * y_sign)


def light_position(
    wiring: Wiring, anchors: list[tuple[LightId, Point]], light: LightId
) -> Point | None:
    """Where light ends up once the grid is flipped, rotated, and slid so that
    every anchor light sits on its required position."""
    positions = untangled_positions(wiring)
    if positions is None or not anchors or light not in positions:
        return None
    if any(anchor not in positions for anchor, _ in anchors):
        return None
    first_anchor, first_target = anchors[0]

    # Try all eight orientations and keep the one where every anchor lines up.
    for swap_axes in [False, True]:
        for x_sign in [1, -1]:
            for y_sign in [1, -1]:
                # Slide the grid so the first anchor lands on its target.
                first = reoriented(positions[first_anchor], swap_axes, x_sign, y_sign)
                slide = Vector.between(first, first_target)

                anchors_line_up = True
                for anchor, target in anchors:
                    turned = reoriented(positions[anchor], swap_axes, x_sign, y_sign)
                    if turned.shifted_by(slide) != target:
                        anchors_line_up = False
                        break
                if anchors_line_up:
                    turned = reoriented(positions[light], swap_axes, x_sign, y_sign)
                    return turned.shifted_by(slide)
    return None


# Turn file text into the wiring: each line is "light-neighbor,neighbor,...".
def parse(text: str) -> Data:
    wiring: Wiring = {}
    for line in text.splitlines():
        if "-" not in line:
            raise ValueError(f"Expected light-neighbors: {line}")
        light_text, neighbors_text = line.split("-", maxsplit=1)
        light = int(light_text)
        for neighbor_text in neighbors_text.split(","):
            neighbor = int(neighbor_text)
            # setdefault finds the light's set, creating an empty one first if needed.
            wiring.setdefault(light, set()).add(neighbor)
            wiring.setdefault(neighbor, set()).add(light)
    return wiring


# Find the ID of the light in the middle of the grid.
def part1(wiring: Data) -> Answer:
    middle = middle_light(wiring)
    if middle is None:
        # The puzzle promises a square grid with an exact middle.
        raise ValueError("A square grid of lights should have one middle light")
    return str(middle)


# Find the coordinates of light 2026 once the grid is oriented by the anchors.
def part2(wiring: Data) -> Answer:
    position = light_position(wiring, ANCHORS, TARGET_LIGHT)
    if position is None:
        # The puzzle promises the anchors fit and the target light exists.
        raise ValueError("The anchors should fix one orientation with the target light")
    return f"{position.x},{position.y}"


def main() -> None:
    run("data/day06.txt", parse, part1, part2)


if __name__ == "__main__":
    main()
else:
    import unittest

    SAMPLE = """\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"""

    class Day06Samples(unittest.TestCase):
        def test_part1_sample(self) -> None:
            data = parse(SAMPLE)
            answer = part1(data)
            self.assertEqual(answer, "6")

        def test_part2_sample(self) -> None:
            data = parse(SAMPLE)
            anchors = [(1, Point(11, 20)), (2, Point(10, 22)), (3, Point(12, 20))]
            position = light_position(data, anchors, 7)
            self.assertEqual(position, Point(12, 22))
