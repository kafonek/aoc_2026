"""Model 2D grid data that needs to be traversed and examined.

Named cells, points, and vectors make movement and bounds checks easier to read
than repeated index arithmetic on a flat list or list of lists. This small
abstraction focuses on navigating cells; it does not need the table operations
of pandas or the broader array operations of NumPy.
Puzzle-specific rules stay in the day files.

Coordinates use x to the right and y downward.
"""

from dataclasses import dataclass
from typing import Generic, Iterator, TypeVar

T = TypeVar("T")


# A coordinate in the grid (a Cell holds a Point plus a value).
@dataclass(frozen=True, slots=True)
class Point:
    x: int
    y: int

    def shifted_by(self, vector: "Vector") -> "Point":
        return Point(self.x + vector.dx, self.y + vector.dy)


# A step from one point to another (dx, dy). Shift a Point by it to find a
# new Point, or rotate it by 90 degrees to turn and face a new direction.
@dataclass(frozen=True, slots=True)
class Vector:
    dx: int
    dy: int

    @classmethod
    def between(cls, start: Point, end: Point) -> "Vector":
        return cls(end.x - start.x, end.y - start.y)

    def rotate(self, degrees: int) -> "Vector":
        """Rotate by whole quarter-turns; positive degrees turn clockwise."""
        if degrees % 90 != 0:
            raise GridError("Rotation must be a multiple of 90 degrees")
        angle = degrees % 360
        if angle == 0:
            return self
        if angle == 90:
            return Vector(-self.dy, self.dx)
        if angle == 180:
            return Vector(-self.dx, -self.dy)
        return Vector(self.dy, -self.dx)


# One square of the grid: where it is (point) and what it holds (value).
@dataclass(frozen=True, slots=True)
class Cell(Generic[T]):
    point: Point
    value: T


# Raised when building a Grid or rotating a Vector fails.
class GridError(ValueError):
    pass


# A rectangle of cells, stored row by row and looked up by Point.
class Grid(Generic[T]):
    def __init__(self, values: list[list[T]]) -> None:
        if values and any(len(row) != len(values[0]) for row in values):
            raise GridError("Grid rows must have the same width")
        self._rows = [
            [Cell(Point(x, y), value) for x, value in enumerate(row)]
            for y, row in enumerate(values)
        ]

    def __iter__(self) -> Iterator[Cell[T]]:
        """Visit cells row by row, left to right."""
        for row in self._rows:
            yield from row

    def get(self, point: Point) -> Cell[T] | None:
        if point.y < 0 or point.y >= len(self._rows):
            return None
        row = self._rows[point.y]
        if point.x < 0 or point.x >= len(row):
            return None
        return row[point.x]

    def row(self, y: int) -> Iterator[Cell[T]]:
        """Iterate original cells left to right; an invalid row is empty."""
        if 0 <= y < len(self._rows):
            yield from self._rows[y]

    def column(self, x: int) -> Iterator[Cell[T]]:
        """Iterate original cells top to bottom; an invalid column is empty."""
        for row in self._rows:
            if 0 <= x < len(row):
                yield row[x]

    def offset(self, start: Point, vector: Vector) -> Cell[T] | None:
        """Look up the destination, returning None when it is outside the grid."""
        return self.get(start.shifted_by(vector))
