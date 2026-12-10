use std::fmt::Display;

use crate::point::Point;
/// Grid struct to work with points, grid can be chars or ints
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid<T> {
    pub width: usize,
    pub height: usize,
    pub bytes: Vec<T>,
}

impl Grid<u8> {
    pub fn new_from_str(input: &str) -> Self {
        let raw: Vec<_> = input.lines().map(str::as_bytes).collect();
        let width = raw.first().expect("No first line").len();
        let height = raw.len();
        let bytes = raw.concat();

        Self {
            width,
            height,
            bytes,
        }
    }
}

impl<T: Copy> Grid<T> {
    pub fn new(width: usize, height: usize, initial_value: T) -> Grid<T> {
        Grid {
            width,
            height,
            bytes: vec![initial_value; width * height],
        }
    }
}

impl Display for Grid<u8> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in self.bytes.chunks(self.width) {
            writeln!(
                f,
                "{}",
                str::from_utf8(row).expect("Should have gotten a row")
            )?
        }

        Ok(())
    }
}

impl<T: PartialEq> Grid<T> {
    /// Finds a given value inside of the grid
    pub fn find(&self, needle: &T) -> Option<Point> {
        self.bytes
            .iter()
            .position(|e| e == needle)
            .map(|idx| self.point_of(idx))
    }

    /// Finds all given values inside of the grid, starting at the top left and
    /// moving right and then down.
    #[must_use = "Iterators are lazy and do nothing unless consumed"]
    pub fn find_all(&self, needle: &T) -> impl Iterator<Item = Point> {
        self.bytes
            .iter()
            .enumerate()
            .filter(move |&(_, e)| e == needle)
            .map(|(idx, _)| self.point_of(idx))
    }
}

impl<T> Grid<T> {
    fn contains(&self, point: &Point) -> bool {
        0 <= point.x && point.x < self.width as i32 && 0 <= point.y && point.y < self.height as i32
    }

    fn point_of(&self, idx: usize) -> Point {
        Point::new((idx % self.width) as i32, (idx / self.width) as i32)
    }

    pub fn get(&self, point: &Point) -> Option<&T> {
        if !self.contains(point) {
            return None;
        }
        self.bytes
            .get((self.width * point.y as usize) + point.x as usize)
    }

    pub fn get_mut(&mut self, point: &Point) -> Option<&mut T> {
        if !self.contains(point) {
            return None;
        }
        self.bytes
            .get_mut((self.width * point.y as usize) + point.x as usize)
    }
}
