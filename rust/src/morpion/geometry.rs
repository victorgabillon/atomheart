use super::MorpionError;

/// Signed lattice coordinates. Rooted transforms cover the entire i32 domain.
pub type Point = (i32, i32);

/// Declaration order is Python's raw direction index order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Direction {
    Horizontal,
    Vertical,
    Rising,
    Falling,
}
impl Direction {
    pub const ALL: [Self; 4] = [
        Self::Horizontal,
        Self::Vertical,
        Self::Rising,
        Self::Falling,
    ];
    pub fn from_index(index: u8) -> Result<Self, MorpionError> {
        Self::ALL
            .get(usize::from(index))
            .copied()
            .ok_or(MorpionError::InvalidAction)
    }
    pub fn index(self) -> u8 {
        self as u8
    }
    pub fn vector(self) -> Point {
        match self {
            Self::Horizontal => (1, 0),
            Self::Vertical => (0, 1),
            Self::Rising => (1, 1),
            Self::Falling => (1, -1),
        }
    }
}

pub(super) fn offset(point: Point, direction: Direction, steps: i32) -> Option<Point> {
    let (dx, dy) = direction.vector();
    Some((
        point.0.checked_add(dx * steps)?,
        point.1.checked_add(dy * steps)?,
    ))
}

/// A played line, with lexicographically normalized endpoints four unit steps apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Line {
    start: Point,
    end: Point,
}
impl Line {
    pub fn new(a: Point, b: Point) -> Result<Self, MorpionError> {
        let (start, end) = if a <= b { (a, b) } else { (b, a) };
        let delta = (
            i64::from(end.0) - i64::from(start.0),
            i64::from(end.1) - i64::from(start.1),
        );
        if !matches!(delta, (4, 0) | (0, 4) | (4, 4) | (4, -4)) {
            return Err(MorpionError::InvalidGeometry);
        }
        Ok(Self { start, end })
    }
    pub fn start(self) -> Point {
        self.start
    }
    pub fn end(self) -> Point {
        self.end
    }
    pub fn tuple(self) -> (i32, i32, i32, i32) {
        (self.start.0, self.start.1, self.end.0, self.end.1)
    }
    pub fn direction(self) -> Direction {
        match (self.end.0 - self.start.0, self.end.1 - self.start.1) {
            (4, 0) => Direction::Horizontal,
            (0, 4) => Direction::Vertical,
            (4, 4) => Direction::Rising,
            _ => Direction::Falling,
        }
    }
    pub fn points(self) -> [Point; 5] {
        let (dx, dy) = self.direction().vector();
        std::array::from_fn(|i| (self.start.0 + i as i32 * dx, self.start.1 + i as i32 * dy))
    }
}

/// Ordered exactly as `(direction_index, x0, y0, missing_index)` numeric tuples.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Action {
    direction: Direction,
    start: Point,
    missing: u8,
}
impl Action {
    pub fn new(direction: Direction, start: Point, missing: u8) -> Result<Self, MorpionError> {
        if missing >= 5 || offset(start, direction, 4).is_none() {
            return Err(MorpionError::InvalidAction);
        }
        Ok(Self {
            direction,
            start,
            missing,
        })
    }
    pub fn from_tuple(tuple: (u8, i32, i32, u8)) -> Result<Self, MorpionError> {
        Self::new(Direction::from_index(tuple.0)?, (tuple.1, tuple.2), tuple.3)
    }
    pub fn tuple(self) -> (u8, i32, i32, u8) {
        (
            self.direction.index(),
            self.start.0,
            self.start.1,
            self.missing,
        )
    }
    pub fn direction(self) -> Direction {
        self.direction
    }
    pub fn start(self) -> Point {
        self.start
    }
    pub fn missing_index(self) -> u8 {
        self.missing
    }
    pub fn points(self) -> [Point; 5] {
        self.line().points()
    }
    pub fn missing_point(self) -> Point {
        self.points()[usize::from(self.missing)]
    }
    pub fn line(self) -> Line {
        Line {
            start: self.start,
            end: offset(self.start, self.direction, 4).expect("validated action"),
        }
    }
}

/// Python-compatible rooted D4 indices, about the fixed center `(-0.5,-0.5)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Symmetry(u8);
impl Symmetry {
    pub const IDENTITY: Self = Self(0);
    pub const ALL: [Self; 8] = [
        Self(0),
        Self(1),
        Self(2),
        Self(3),
        Self(4),
        Self(5),
        Self(6),
        Self(7),
    ];
    pub fn from_index(index: u8) -> Result<Self, MorpionError> {
        Self::ALL
            .get(usize::from(index))
            .copied()
            .ok_or(MorpionError::InvalidGeometry)
    }
    pub fn index(self) -> u8 {
        self.0
    }
    pub fn point(self, (x, y): Point) -> Point {
        // !x equals -x-1, without overflowing at either signed boundary.
        match self.0 {
            0 => (x, y),
            1 => (!y, x),
            2 => (!x, !y),
            3 => (y, !x),
            4 => (x, !y),
            5 => (!x, y),
            6 => (y, x),
            _ => (!y, !x),
        }
    }
    pub fn line(self, line: Line) -> Line {
        let a = self.point(line.start);
        let b = self.point(line.end);
        if a <= b {
            Line { start: a, end: b }
        } else {
            Line { start: b, end: a }
        }
    }
    pub fn action(self, action: Action) -> Action {
        let line = self.line(action.line());
        let missing = self.point(action.missing_point());
        Action {
            direction: line.direction(),
            start: line.start,
            missing: line
                .points()
                .iter()
                .position(|p| *p == missing)
                .expect("transformed line contains missing point") as u8,
        }
    }
    pub fn inverse(self) -> Self {
        Self([0, 3, 2, 1, 4, 5, 6, 7][usize::from(self.0)])
    }
    /// Apply `self` first, then `next`: `self.then(next).point(p) == next.point(self.point(p))`.
    pub fn then(self, next: Self) -> Self {
        Self::ALL
            .into_iter()
            .find(|candidate| {
                [(0, 0), (1, 0), (0, 1)]
                    .into_iter()
                    .all(|p| candidate.point(p) == next.point(self.point(p)))
            })
            .expect("D4 is closed")
    }
}
