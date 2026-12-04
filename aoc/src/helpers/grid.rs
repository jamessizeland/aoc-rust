use crate::helpers::point::Point;
use anyhow::{Result, bail};
use colored::Colorize;
use std::{
    cell::RefCell,
    collections::HashSet,
    fmt::Display,
    mem::replace,
    ops::{Bound, Range, RangeBounds},
};

/// 2D Grid of data points
pub struct GridInput {
    cells: Vec<Vec<char>>,
    width: usize,
    height: usize,
    highlighted: RefCell<HashSet<Point>>,
}

impl Display for GridInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (point, value) in self.iter() {
            if point.x == 0 && point.y > 0 {
                writeln!(f)?; // add newline
            }
            match self.is_marked(point) {
                true => write!(f, "{}", value.to_string().red())?,
                false => write!(f, "{}", value)?,
            }
        }
        Ok(())
    }
}

impl GridInput {
    pub(crate) fn new(input: &str) -> Self {
        let cells: Vec<Vec<char>> = input
            .trim()
            .lines()
            .map(|line| line.chars().collect())
            .collect();

        let height = cells.len();
        let width = cells.first().map_or(0, Vec::len);

        assert!(height > 0, "grid has no height");
        debug_assert!(
            cells.iter().all(|row| row.len() == width),
            "grid rows have inconsistent widths"
        );

        Self {
            cells,
            width,
            height,
            highlighted: RefCell::new(HashSet::new()),
        }
    }
    /// Mark a data point for highlighting later
    pub fn mark(&self, point: Point) {
        self.highlighted.borrow_mut().insert(point);
    }
    /// Check if a data point is marked as highlighted
    pub fn is_marked(&self, point: Point) -> bool {
        self.highlighted.borrow().contains(&point)
    }
    /// Remove all highlighting, returning the previously
    /// highlighted points
    pub fn consume_marks(&self) -> HashSet<Point> {
        self.highlighted.replace(HashSet::new())
    }
    /// Get the height of the puzzle grid
    pub fn height(&self) -> usize {
        self.height
    }
    /// Get the width of the puzzle grid
    pub fn width(&self) -> usize {
        self.width
    }
    /// Get the value at x,y in the puzzle grid, if it is a number.
    pub fn get_digit(&self, point: Point) -> Option<u32> {
        self.get(point).and_then(|val| val.to_digit(10))
    }
    /// Find the first instance of an element in the puzzle grid.
    pub fn find(&self, element: char) -> Option<Point> {
        self.iter()
            .find_map(|(point, val)| if val == element { Some(point) } else { None })
    }
    /// Iterate through all of the orthogonal neighbouring coordinates of
    /// this point in the puzzle grid.
    pub fn neighbours(&self, point: Point) -> impl Iterator<Item = (Point, char)> + '_ {
        point
            .neighbours()
            .into_iter()
            .filter_map(|p| self.get(p).map(|ch| (p, ch)))
    }
    /// Iterate through all of the orthogonal and diagonal neighbouring
    /// coordinates of this point in the puzzle grid.
    pub fn neighbours_extended(&self, point: Point) -> impl Iterator<Item = (Point, char)> + '_ {
        point
            .neighbours_extended()
            .into_iter()
            .filter_map(|p| self.get(p).map(|ch| (p, ch)))
    }
    /// Get the value at x,y in the puzzle grid.
    pub fn get(&self, point: Point) -> Option<char> {
        let x = usize::try_from(point.x).ok()?;
        let y = usize::try_from(point.y).ok()?;
        self.cells.get(y)?.get(x).copied()
    }
    /// Update the puzzle grid data point, returns the old value if available
    pub fn set(&mut self, point: Point, value: char) -> Option<char> {
        let x = usize::try_from(point.x).ok()?;
        let y = usize::try_from(point.y).ok()?;
        let cell = self.cells.get_mut(y)?.get_mut(x)?;
        Some(replace(cell, value))
    }
}

impl GridInput {
    /// Returns an iterator over the slice.
    /// The iterator yields all items from start to end.
    pub fn iter(&self) -> impl Iterator<Item = (Point, char)> + '_ {
        self.cells.iter().enumerate().flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .map(move |(x, &ch)| (Point::new(x, y), ch))
        })
    }
    /// Returns an iterator over the slice.
    /// The iterator yields all items in rows, starting from p, to end like so:
    ///
    /// ```
    /// "..p1
    /// 2345
    /// 6789"
    /// ```
    pub fn iter_after(&self, start: Point) -> Result<impl Iterator<Item = (Point, char)> + '_> {
        let width = self.width();
        let height = self.height();
        if start.x < 0 || start.y < 0 || start.x > width as i16 || start.y > height as i16 {
            bail!("start is outside of the grid: {start:?}");
        }
        let (x, y) = (start.x as usize, start.y as usize);
        let skip = y * width + x.min(width);

        Ok(self.iter().skip(skip))
    }
    fn resolve_range(bounds: impl RangeBounds<usize>, len: usize) -> Range<usize> {
        let start = match bounds.start_bound() {
            Bound::Included(&s) => s,
            Bound::Excluded(&s) => s.saturating_add(1),
            Bound::Unbounded => 0,
        };

        let end = match bounds.end_bound() {
            Bound::Included(&e) => e.saturating_add(1),
            Bound::Excluded(&e) => e,
            Bound::Unbounded => len,
        };

        let start = start.min(len);
        let end = end.clamp(start, len);
        start..end
    }
    pub fn iter_rect(
        &self,
        x_range: impl RangeBounds<usize>,
        y_range: impl RangeBounds<usize>,
    ) -> impl Iterator<Item = (Point, char)> + '_ {
        let y_range = Self::resolve_range(y_range, self.height());
        let x_bounds = Self::resolve_range(x_range, self.width());
        let y_start = y_range.start;

        self.cells[y_range]
            .iter()
            .enumerate()
            .flat_map(move |(dy, row)| {
                let y = y_start + dy;
                let x_start = x_bounds.start.min(row.len());
                let x_end = x_bounds.end.min(row.len());

                row[x_start..x_end]
                    .iter()
                    .enumerate()
                    .map(move |(dx, &ch)| (Point::vector((x_start + dx) as i16, y as i16), ch))
            })
    }
}

#[cfg(test)]
mod test {
    use crate::prelude::*;

    const TEST_INPUT: &str = "abcdefg\nhijklmn\nopqrstu\n1234567";

    fn get_test_input() -> GridInput {
        Input::from_literal(TEST_INPUT).to_grid()
    }

    #[test]
    fn grid_dimensions() {
        let grid = get_test_input();
        assert_eq!(grid.width, 7);
        assert_eq!(grid.height, 4);
    }

    #[test]
    fn test_inside_grid_point() {
        let grid = get_test_input();
        let point = Point::new(6, 2);
        let result = grid.get(point);
        assert_eq!(result, Some('u'))
    }
    #[test]
    fn test_outside_grid_point() {
        let grid = get_test_input();
        let point = Point::new(6, 99);
        let result = grid.get(point);
        assert_eq!(result, None)
    }
    #[test]
    fn test_parse_grid_point() {
        let grid = get_test_input();
        let point = Point::new(2, 3);
        let result = grid.get_digit(point);
        assert_eq!(result, Some(3))
    }
    #[test]
    fn iterate_over_grid_points() {
        let grid = get_test_input();
        for (point, _value) in grid.iter() {
            // coordinates should run from (0,0) to (W,H) row by row
            if grid
                .neighbours(point)
                .map(|(_point, value)| value)
                .contains(&'j')
            {
                grid.mark(point);
            }
        }
        println!("{grid}"); // show map with marked datapoints
        assert!(grid.is_marked(Point::new(2, 0)))
    }
    #[test]
    fn update_grid_point() {
        let mut grid = get_test_input();
        let point = Point::new(6, 2);
        assert_eq!(grid.get(point), Some('u'));
        grid.set(point, 'q');
        assert_eq!(grid.get(point), Some('q'));
    }
    #[test]
    fn iterate_skipped() {
        let grid = get_test_input();
        let start = Point::new(3, 2);
        let points = grid
            .iter_after(start)
            .unwrap()
            .map(|(_, v)| v)
            .collect_vec();
        assert_eq!(
            vec!['r', 's', 't', 'u', '1', '2', '3', '4', '5', '6', '7'],
            points
        );
    }
    #[test]
    fn iterate_rectangle() {
        let grid = get_test_input();
        let points = grid.iter_rect(2.., 2..3).map(|(_, v)| v).collect_vec();
        assert_eq!(vec!['q', 'r', 's', 't', 'u'], points);
    }
}
