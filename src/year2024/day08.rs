use std::collections::{HashMap, HashSet};

use crate::{load_input, parse_grid_char};
use anyhow::Result;
use itertools::Itertools;

pub fn solve() -> Result<()> {
    let input = load_input(2024, 8)?;
    let start = std::time::Instant::now();
    let part1 = solve_part1(&input);
    let p1 = std::time::Instant::now();
    println!("Day 8 part 1: {} in {} μs", part1, (p1 - start).as_micros());
    let start2 = std::time::Instant::now();
    let part2 = solve_part2(&input);
    let p2 = std::time::Instant::now();
    println!(
        "Day 8 part 2: {} in {} μs",
        part2,
        (p2 - start2).as_micros()
    );
    Ok(())
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Point {
    x: i32,
    y: i32,
}

fn parse_antennae(puzz: &[Vec<char>]) -> HashMap<String, Vec<Point>> {
    let mut antennae: HashMap<String, Vec<Point>> = HashMap::new();
    // Loop through the grid and build a hashmap of all of the points
    for (y, row) in puzz.iter().enumerate() {
        for (x, antenna) in row.iter().enumerate() {
            if *antenna != '.' {
                antennae
                    .entry(antenna.to_string())
                    .or_default()
                    .push(Point {
                        x: x as i32,
                        y: y as i32,
                    });
            }
        }
    }
    antennae
}

fn solve_part1(input: &str) -> i32 {
    let puzz = parse_grid_char(input);
    let dim_x = puzz[0].len();
    let dim_y = puzz.len();
    let mut antinodes: HashSet<[i32; 2]> = HashSet::new();
    let antennae = parse_antennae(&puzz);

    // Next we can loop through our hashmap, and if we have 2 or more antennae,
    // see if the antinode falls inside the grid
    for (_, points) in antennae.iter() {
        if points.len() >= 2 {
            // Go through all permutations of the Points
            let prod = points.iter().array_combinations::<2>();
            for [p1, p2] in prod {
                let dx: i32 = p1.x - p2.x;
                let dy: i32 = (p1.y - p2.y).abs();
                // Figure out the first antinode location.
                let (upper_point, lower_point) = if p1.y <= p2.y { (p1, p2) } else { (p2, p1) };
                let y1: i32 = upper_point.y - dy;
                let x1: i32 = upper_point.x + dx;
                if y1 >= 0 && x1 >= 0 && x1 < dim_x as i32 {
                    antinodes.insert([x1, y1]);
                }
                // Figure out the 2nd antinode location
                let y2: i32 = lower_point.y + dy;
                let x2: i32 = lower_point.x - dx;
                if y2 < dim_y as i32 && x2 >= 0 && x2 < dim_x as i32 {
                    antinodes.insert([x2, y2]);
                }
            }
        }
    }
    antinodes.len() as i32
}

fn solve_part2(input: &str) -> i32 {
    let puzz = parse_grid_char(input);
    let dim_x = puzz[0].len();
    let dim_y = puzz.len();
    let mut antinodes: HashSet<[i32; 2]> = HashSet::new();
    let antennae = parse_antennae(&puzz);

    // Next we can loop through our hashmap, and then extend the antennae until
    // we're outside of the grid.
    for (_, points) in antennae.iter() {
        if points.len() >= 2 {
            // Go through all permutations of the Points
            let prod = points.iter().array_combinations::<2>();
            for [p1, p2] in prod {
                antinodes.insert([p1.x, p1.y]);
                antinodes.insert([p2.x, p2.y]);
                let dx: i32 = p1.x - p2.x;
                let dy: i32 = (p1.y - p2.y).abs();
                // Figure out the first antinode location.
                let (upper_point, lower_point) = if p1.y <= p2.y { (p1, p2) } else { (p2, p1) };
                let mut y1: i32 = upper_point.y - dy;
                let mut x1: i32 = upper_point.x + dx;
                while y1 >= 0 && x1 >= 0 && x1 < dim_x as i32 {
                    antinodes.insert([x1, y1]);
                    y1 -= dy;
                    x1 += dx;
                }
                // Figure out the 2nd antinode location
                let mut y2: i32 = lower_point.y + dy;
                let mut x2: i32 = lower_point.x - dx;
                while y2 < dim_y as i32 && x2 >= 0 && x2 < dim_x as i32 {
                    antinodes.insert([x2, y2]);
                    y2 += dy;
                    x2 -= dx;
                }
            }
        }
    }
    antinodes.len() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "............
........0...
.....0......
.......0....
....0.......
......A.....
............
............
........A...
.........A..
............
............";

    #[test]
    fn test_part_one() {
        let ans = 14;
        assert_eq!(ans, solve_part1(EXAMPLE));
    }
    #[test]
    fn test_part_two() {
        let ans = 34;
        assert_eq!(ans, solve_part2(EXAMPLE));
    }
}
