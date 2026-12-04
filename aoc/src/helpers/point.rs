use std::ops::{Add, Sub};

/// Single point within a Grid
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Point {
    pub x: i16,
    pub y: i16,
}

impl Point {
    pub fn new(x: usize, y: usize) -> Self {
        Self {
            x: x as i16,
            y: y as i16,
        }
    }

    pub fn vector(x: i16, y: i16) -> Self {
        Self { x, y }
    }

    /// Returns the 4 cardinal neighbors (Up, Down, Left, Right)
    pub fn neighbours(&self) -> Vec<Point> {
        vec![
            Point::vector(self.x, self.y - 1), // Up
            Point::vector(self.x, self.y + 1), // Down
            Point::vector(self.x - 1, self.y), // Left
            Point::vector(self.x + 1, self.y), // Right
        ]
    }

    /// Returns the 8 neighbors (Cardinal + Diagonals)
    pub fn neighbours_extended(&self) -> Vec<Point> {
        let mut points = Vec::new();
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                points.push(Point::vector(self.x + dx, self.y + dy));
            }
        }
        points
    }
}

impl Point {
    pub fn up(self) -> Self {
        self + UP
    }
    pub fn down(self) -> Self {
        self + DOWN
    }
    pub fn left(self) -> Self {
        self + LEFT
    }
    pub fn right(self) -> Self {
        self + RIGHT
    }
    pub fn down_by(self, vector: i16) -> Self {
        self + Point::vector(0, vector)
    }
    pub fn right_by(self, vector: i16) -> Self {
        self + Point::vector(vector, 0)
    }
}

// Allows generic addition: Point + Point
impl Add for Point {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Sub for Point {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

// Common directional constants
pub const UP: Point = Point { x: 0, y: -1 };
pub const DOWN: Point = Point { x: 0, y: 1 };
pub const LEFT: Point = Point { x: -1, y: 0 };
pub const RIGHT: Point = Point { x: 1, y: 0 };
