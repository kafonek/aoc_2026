//! Grid coordinates use x to the right and y downward.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

impl Point {
    pub fn shifted_by(self, vector: Vector) -> Self {
        Self {
            x: self.x + vector.dx,
            y: self.y + vector.dy,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Vector {
    pub dx: i64,
    pub dy: i64,
}

impl Vector {
    pub fn between(start: Point, end: Point) -> Self {
        Self {
            dx: end.x - start.x,
            dy: end.y - start.y,
        }
    }

    /// Rotate by whole quarter-turns; positive degrees turn clockwise.
    pub fn rotate(self, degrees: i32) -> Result<Self, GridError> {
        if degrees % 90 != 0 {
            return Err(GridError::InvalidRotation);
        }
        Ok(match degrees.rem_euclid(360) {
            0 => self,
            90 => Self {
                dx: -self.dy,
                dy: self.dx,
            },
            180 => Self {
                dx: -self.dx,
                dy: -self.dy,
            },
            _ => Self {
                dx: self.dy,
                dy: -self.dx,
            },
        })
    }
}

#[derive(Debug)]
pub struct Cell<T> {
    pub point: Point,
    pub value: T,
}

pub struct Grid<T> {
    rows: Vec<Vec<Cell<T>>>,
}

#[derive(Debug)]
pub enum GridError {
    UnequalRowWidths,
    InvalidRotation,
    ZeroLengthSide,
    OutOfGrid,
}

impl std::fmt::Display for GridError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::InvalidRotation => "Rotation must be a multiple of 90 degrees",
            Self::UnequalRowWidths => "Grid rows must have the same width",
            Self::ZeroLengthSide => "A square must have a nonzero side",
            Self::OutOfGrid => "A square corner is outside the grid",
        })
    }
}

impl std::error::Error for GridError {}

impl<T> Grid<T> {
    pub fn new(values: Vec<Vec<T>>) -> Result<Self, GridError> {
        if let Some(first) = values.first()
            && values.iter().any(|row| row.len() != first.len())
        {
            return Err(GridError::UnequalRowWidths);
        }
        let mut rows = Vec::new();
        for (y, values) in values.into_iter().enumerate() {
            let mut row = Vec::new();
            for (x, value) in values.into_iter().enumerate() {
                row.push(Cell {
                    point: Point {
                        x: x as i64,
                        y: y as i64,
                    },
                    value,
                });
            }
            rows.push(row);
        }
        Ok(Self { rows })
    }

    /// Visit cells row by row, left to right. Day 3 relies on this order.
    pub fn iter(&self) -> impl Iterator<Item = &Cell<T>> {
        self.rows.iter().flatten()
    }

    pub fn get(&self, point: Point) -> Option<&Cell<T>> {
        let x = usize::try_from(point.x).ok()?;
        let y = usize::try_from(point.y).ok()?;
        self.rows.get(y)?.get(x)
    }

    pub fn snapshot_square(
        &self,
        start: Point,
        side: Vector,
    ) -> Result<SquareSnapshot<'_, T>, GridError> {
        if side.dx == 0 && side.dy == 0 {
            return Err(GridError::ZeroLengthSide);
        }
        let turned_side = side.rotate(90)?;
        let second = start.shifted_by(side);
        let third = second.shifted_by(turned_side);
        let fourth = start.shifted_by(turned_side);
        Ok(SquareSnapshot {
            cells: [
                self.get(start).ok_or(GridError::OutOfGrid)?,
                self.get(second).ok_or(GridError::OutOfGrid)?,
                self.get(third).ok_or(GridError::OutOfGrid)?,
                self.get(fourth).ok_or(GridError::OutOfGrid)?,
            ],
        })
    }
}

/// Four original cells in clockwise order; no grid values are copied.
pub struct SquareSnapshot<'a, T> {
    pub cells: [&'a Cell<T>; 4],
}

impl SquareSnapshot<'_, bool> {
    pub fn is_all_true(&self) -> bool {
        self.cells.iter().all(|cell| cell.value)
    }
}
