//! Model 2D grid data that needs to be traversed and examined.
//!
//! Named cells, points, and vectors make movement and bounds checks easier to read
//! than repeated index arithmetic on a flat Vec or Vec<Vec<T>>. This small
//! abstraction focuses on navigating cells; it does not need the table operations
//! of pandas/Polars or the broader linear algebra tools of nalgebra.
//! Puzzle-specific rules stay in the day files.
//!
//! Coordinates use x to the right and y downward.

// A coordinate in the grid (a Cell holds a Point plus a value).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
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

    /// The four points one step up, down, left and right of this one.
    pub fn neighbors(self) -> [Self; 4] {
        [(0, -1), (0, 1), (-1, 0), (1, 0)].map(|(dx, dy)| self.shifted_by(Vector { dx, dy }))
    }
}

// A step from one point to another (dx, dy). Shift a Point by it to find a
// new Point, or rotate it by 90 degrees to turn and face a new direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

// One square of the grid: where it is (point) and what it holds (value).
#[derive(Debug, Clone)]
pub struct Cell<T> {
    pub point: Point,
    pub value: T,
}

// A rectangle of cells, stored row by row and looked up by Point.
#[derive(Clone)]
pub struct Grid<T> {
    rows: Vec<Vec<Cell<T>>>,
}

// The ways building a Grid or rotating a Vector can fail.
#[derive(Debug)]
pub enum GridError {
    UnequalRowWidths,
    InvalidRotation,
}

impl std::fmt::Display for GridError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::InvalidRotation => "Rotation must be a multiple of 90 degrees",
            Self::UnequalRowWidths => "Grid rows must have the same width",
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
                    // Grid indexes are far below i64::MAX, so `as` loses nothing.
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

    /// Visit cells row by row, left to right.
    pub fn iter(&self) -> impl Iterator<Item = &Cell<T>> {
        self.rows.iter().flatten()
    }

    pub fn get(&self, point: Point) -> Option<&Cell<T>> {
        let x = usize::try_from(point.x).ok()?;
        let y = usize::try_from(point.y).ok()?;
        self.rows.get(y)?.get(x)
    }

    /// Like get, but the cell can be changed through the borrow.
    pub fn get_mut(&mut self, point: Point) -> Option<&mut Cell<T>> {
        let x = usize::try_from(point.x).ok()?;
        let y = usize::try_from(point.y).ok()?;
        self.rows.get_mut(y)?.get_mut(x)
    }

    /// Borrow a whole row, or return None when the row is outside the grid.
    pub fn row(&self, y: i64) -> Option<&[Cell<T>]> {
        let y = usize::try_from(y).ok()?;
        self.rows.get(y).map(Vec::as_slice)
    }

    /// Visit a column top to bottom; an invalid column yields no cells.
    pub fn column(&self, x: i64) -> impl Iterator<Item = &Cell<T>> {
        let x = usize::try_from(x).ok();
        self.rows.iter().filter_map(move |row| row.get(x?))
    }

    /// Look up the destination, returning None when it is outside the grid.
    pub fn offset(&self, start: Point, vector: Vector) -> Option<&Cell<T>> {
        self.get(start.shifted_by(vector))
    }
}
