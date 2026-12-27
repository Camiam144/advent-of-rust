use anyhow::{Context, Result};
use std::path::PathBuf;

pub mod grid;
pub mod point;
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

/// Disjoint set implementation stolen from some DSA website for rust
#[derive(Debug, Default, Clone)]
pub struct DisjointSet {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl DisjointSet {
    /// Create a new DisjointSet with "n" elements. Each element is initially in it's own set.
    pub fn new(n: usize) -> Self {
        let mut parent = vec![0; n];
        let size = vec![1; n];

        for (i, item) in parent.iter_mut().enumerate() {
            *item = i;
        }

        DisjointSet { parent, size }
    }

    // Path compression. I don't fully understand how this recursive function works or why it works.
    pub fn find(&mut self, i: usize) -> usize {
        if self.parent[i] == i {
            i
        } else {
            let root = self.find(self.parent[i]);
            self.parent[i] = root;
            root
        }
    }

    /// Determine if two elements are connected
    pub fn is_connected(&mut self, i: usize, j: usize) -> bool {
        self.find(i) == self.find(j)
    }

    /// Union two sets together, return true if successful or false if already in the same set.
    pub fn union(&mut self, i: usize, j: usize) -> bool {
        let root_i = self.find(i);
        let root_j = self.find(j);

        // Already in the same set
        if root_i == root_j {
            return false;
        }

        if self.size[root_i] < self.size[root_j] {
            self.parent[root_i] = root_j;
            self.size[root_j] += self.size[root_i];
        } else {
            self.parent[root_j] = root_i;
            self.size[root_i] += self.size[root_j];
        }
        true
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
