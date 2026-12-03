"""Grid coordinates use x to the right and y downward."""

from dataclasses import dataclass
from typing import Generic, Iterator, TypeVar

T = TypeVar("T")


@dataclass(frozen=True)
class Point:
    x: int
    y: int

    def shifted_by(self, vector: "Vector") -> "Point":
        return Point(self.x + vector.dx, self.y + vector.dy)


@dataclass(frozen=True)
class Vector:
    dx: int
    dy: int

    @classmethod
    def between(cls, start: Point, end: Point) -> "Vector":
        return cls(end.x - start.x, end.y - start.y)

    def rotate_clockwise(self) -> "Vector":
        # With y increasing downward, right becomes down.
        return Vector(-self.dy, self.dx)


@dataclass(frozen=True)
class Cell(Generic[T]):
    point: Point
    value: T


@dataclass(frozen=True)
class SquareSnapshot(Generic[T]):
    """Four original cells in clockwise order; no grid values are copied."""

    cells: tuple[Cell[T], Cell[T], Cell[T], Cell[T]]

    def is_all_true(self: "SquareSnapshot[bool]") -> bool:
        return all(cell.value for cell in self.cells)


class GridError(ValueError):
    pass


class OutOfGrid(GridError):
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

    def snapshot_square(self, start: Point, side: Vector) -> SquareSnapshot[T]:
        if side.dx == 0 and side.dy == 0:
            raise GridError("A square must have a nonzero side")
        turned_side = side.rotate_clockwise()
        second = start.shifted_by(side)
        third = second.shifted_by(turned_side)
        fourth = start.shifted_by(turned_side)
        cells = []
        for point in (start, second, third, fourth):
            cell = self.get(point)
            if cell is None:
                raise OutOfGrid("A square corner is outside the grid")
            cells.append(cell)
        return SquareSnapshot((cells[0], cells[1], cells[2], cells[3]))
