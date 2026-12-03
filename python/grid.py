"""Grid coordinates use x to the right and y downward."""

from dataclasses import dataclass
from typing import Generic, Iterator, TypeVar

T = TypeVar("T")


@dataclass(frozen=True, slots=True)
class Point:
    x: int
    y: int

    def shifted_by(self, vector: "Vector") -> "Point":
        return Point(self.x + vector.dx, self.y + vector.dy)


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


@dataclass(frozen=True, slots=True)
class Cell(Generic[T]):
    point: Point
    value: T


@dataclass(frozen=True, slots=True)
class SquareSnapshot(Generic[T]):
    """Four original cells in clockwise order; no grid values are copied."""

    cells: tuple[Cell[T], Cell[T], Cell[T], Cell[T]]

    def is_all_true(self: "SquareSnapshot[bool]") -> bool:
        return all(cell.value for cell in self.cells)


class GridError(ValueError):
    pass


class Grid(Generic[T]):
    def __init__(self, values: list[list[T]]) -> None:
        if values and any(len(row) != len(values[0]) for row in values):
            raise GridError("Grid rows must have the same width")
        self._rows = [
            [Cell(Point(x, y), value) for x, value in enumerate(row)]
            for y, row in enumerate(values)
        ]

    def __iter__(self) -> Iterator[Cell[T]]:
        """Visit cells row by row, left to right. Day 3 relies on this order."""
        for row in self._rows:
            yield from row

    def get(self, point: Point) -> Cell[T] | None:
        if point.y < 0 or point.y >= len(self._rows):
            return None
        row = self._rows[point.y]
        if point.x < 0 or point.x >= len(row):
            return None
        return row[point.x]

    def snapshot_square(self, start: Point, side: Vector) -> SquareSnapshot[T] | None:
        """Borrow the four corners clockwise, or return None if they do not fit."""
        if side.dx == 0 and side.dy == 0:
            raise GridError("A square must have a nonzero side")

        # Work with coordinates first: most candidates extend outside the grid.
        # Turning (dx, dy) clockwise gives (-dy, dx), since y increases downward.
        second_x = start.x + side.dx
        second_y = start.y + side.dy
        third_x = second_x - side.dy
        third_y = second_y + side.dx
        fourth_x = start.x - side.dy
        fourth_y = start.y + side.dx

        height = len(self._rows)
        width = len(self._rows[0]) if height else 0
        if not (
            0 <= start.x < width
            and 0 <= start.y < height
            and 0 <= second_x < width
            and 0 <= second_y < height
            and 0 <= third_x < width
            and 0 <= third_y < height
            and 0 <= fourth_x < width
            and 0 <= fourth_y < height
        ):
            return None

        # The cells already contain Points; no temporary corner objects are needed.
        return SquareSnapshot(
            (
                self._rows[start.y][start.x],
                self._rows[second_y][second_x],
                self._rows[third_y][third_x],
                self._rows[fourth_y][fourth_x],
            )
        )
