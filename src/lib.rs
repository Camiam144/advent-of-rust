use anyhow::{Context, Result};
use std::{
    fmt::Display,
    ops::{Add, AddAssign, Mul, MulAssign, Sub, SubAssign},
    path::PathBuf,
};

pub mod template;
pub mod year2024;
pub mod year2025;
pub mod year2026;

pub fn get_input_path(year: u16, day: u8) -> PathBuf {
    PathBuf::from(format!("input/year{}/day{:02}.txt", year, day))
}

pub fn load_input(year: u16, day: u8) -> Result<String> {
    let path = get_input_path(year, day);
    std::fs::read_to_string(&path)
        .with_context(|| format!("Failed to read input file {}", path.display()))
}

/// Parses a typical input grid of numbers into a vec of vec of numbers
pub fn parse_grid_i32(input: &str) -> Vec<Vec<i32>> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            line.split_whitespace()
                .map(|s| s.parse::<i32>().expect("Couldn't parse number"))
                .collect()
        })
        .collect()
}

/// Parses a typical input grid in a vec of vec of chars
pub fn parse_grid_char(input: &str) -> Vec<Vec<char>> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.trim())
        .map(|s| s.trim().chars().collect())
        .collect()
}

/// Point structure for ease of use on grid problems.
/// Also has a manhattan distance function for convienence.
#[derive(Debug, Default, Hash, PartialEq, Eq, Clone, Copy)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

pub const UP: Point = Point { x: 0, y: -1 };
pub const DOWN: Point = Point { x: 0, y: 1 };
pub const LEFT: Point = Point { x: -1, y: 0 };
pub const RIGHT: Point = Point { x: 1, y: 0 };
pub const ORTHOGONAL: [Point; 4] = [UP, RIGHT, DOWN, LEFT];

impl Point {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn manhattan(&self, other: &Point) -> i32 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }
}

impl Add for Point {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl AddAssign for Point {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl<T: Into<i32>> Mul<T> for Point {
    type Output = Self;

    fn mul(self, rhs: T) -> Self::Output {
        let scalar = rhs.into();
        Self::new(self.x * scalar, self.y * scalar)
    }
}

impl<T: Into<i32>> MulAssign<T> for Point {
    fn mul_assign(&mut self, rhs: T) {
        let scalar = rhs.into();
        self.x *= scalar;
        self.y *= scalar;
    }
}

impl Sub for Point {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl SubAssign for Point {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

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

// Ripped this from another template kinda
pub type SolverFn = fn() -> anyhow::Result<()>;
pub struct Solutions;

impl Solutions {
    pub fn get_solver(year: u16, day: u8) -> Option<SolverFn> {
        match year {
            2024 => Self::get_year_sols(year2024::SOLUTIONS, day),
            2025 => Self::get_year_sols(year2025::SOLUTIONS, day),
            2026 => Self::get_year_sols(year2026::SOLUTIONS, day),
            _ => None,
        }
    }

    fn get_year_sols(days: &[(&str, SolverFn)], day: u8) -> Option<SolverFn> {
        days.iter()
            .find(|(d, _)| d.parse::<u8>().ok() == Some(day))
            .map(|(_, solver)| *solver)
    }

    pub fn list_years() -> Vec<u16> {
        vec![2024, 2025, 2026]
    }

    pub fn available_days(year: u16) -> Vec<u8> {
        let days = match year {
            2024 => &year2024::SOLUTIONS,
            2025 => &year2025::SOLUTIONS,
            2026 => &year2026::SOLUTIONS,
            _ => return vec![],
        };

        days.iter().filter_map(|(d, _)| d.parse().ok()).collect()
    }
}
