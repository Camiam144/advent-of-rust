use std::collections::HashSet;

use crate::load_input;
use anyhow::Result;

pub fn solve() -> Result<()> {
    let input = load_input(2024, 10)?;
    let start = std::time::Instant::now();
    let part1 = solve_part1(&input);
    let p1 = std::time::Instant::now();
    println!(
        "Day 10 part 1: {} in {} μs",
        part1,
        (p1 - start).as_micros()
    );
    let start2 = std::time::Instant::now();
    let part2 = solve_part2(&input);
    let p2 = std::time::Instant::now();
    println!(
        "Day 10 part 2: {} in {} μs",
        part2,
        (p2 - start2).as_micros()
    );
    Ok(())
}

fn dfs_part_1(puzz: &[Vec<i32>], start_x: usize, start_y: usize) -> i32 {
    let mut trailhead_score = 0;
    let mut stack: Vec<(usize, usize)> = Vec::with_capacity(128);
    let mut visited: HashSet<(usize, usize)> = HashSet::with_capacity(128);
    // Enqueue our first starting point
    stack.push((start_x, start_y));

    while let Some((x, y)) = stack.pop() {
        visited.insert((x, y));
        let current_val = puzz[y][x];

        // Exit condition
        if current_val == 9 {
            trailhead_score += 1;
            continue;
        }

        // Enqueue Up, Down, Left, Right
        let udlr = [
            [x, y.wrapping_sub(1)],
            [x, y + 1],
            [x.wrapping_sub(1), y],
            [x + 1, y],
        ];
        for [dx, dy] in udlr {
            if let Some(row) = puzz.get(dy)
                && let Some(val) = row.get(dx)
                && *val == current_val + 1
                && !visited.contains(&(dx, dy))
            {
                stack.push((dx, dy));
            }
        }
    }

    trailhead_score
}

fn dfs_part_2(puzz: &[Vec<i32>], start_x: usize, start_y: usize) -> i32 {
    let mut trailhead_score = 0;
    let mut stack: Vec<[usize; 2]> = Vec::with_capacity(128);
    // For Part 2, the main difference is we need to track all paths instead of
    // just the final count. This means no early stopping if we've already been
    // somewhere.
    // let mut visited: HashSet<[usize; 2]> = HashSet::with_capacity(128);
    // Enqueue our first starting point
    stack.push([start_x, start_y]);

    while let Some([x, y]) = stack.pop() {
        let current_val = puzz[y][x];

        // Exit condition
        if current_val == 9 {
            trailhead_score += 1;
            continue;
        }

        // Enqueue Up, Down, Left, Right
        let udlr = [
            [x, y.wrapping_sub(1)],
            [x, y + 1],
            [x.wrapping_sub(1), y],
            [x + 1, y],
        ];
        for [dx, dy] in udlr {
            if let Some(row) = puzz.get(dy)
                && let Some(val) = row.get(dx)
                && *val == current_val + 1
            // && !visited.contains(&[dx, dy])
            {
                stack.push([dx, dy]);
            }
        }
    }

    trailhead_score
}
fn parse(input: &str) -> Vec<Vec<i32>> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            line.trim()
                .chars()
                .map(|c| c.to_digit(10).expect("couldn't unwrap digit") as i32)
                .collect()
        })
        .collect()
}

fn solve_part1(input: &str) -> i32 {
    // TODO: implementation
    let grid = parse(input);
    let mut trailhead_score = 0;

    for (y, row) in grid.iter().enumerate() {
        for (x, c) in row.iter().enumerate() {
            if *c == 0 {
                let this_trailhead_score = dfs_part_1(&grid, x, y);
                trailhead_score += this_trailhead_score;
            }
        }
    }

    trailhead_score
}

fn solve_part2(input: &str) -> i32 {
    // TODO: implementation
    let grid = parse(input);
    let mut trailhead_rating = 0;
    // For this one we want the number of unique paths, not just reachable trailheads
    for (y, row) in grid.iter().enumerate() {
        for (x, c) in row.iter().enumerate() {
            if *c == 0 {
                let this_trailhead_rating = dfs_part_2(&grid, x, y);
                trailhead_rating += this_trailhead_rating;
            }
        }
    }

    trailhead_rating
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "89010123
78121874
87430965
96549874
45678903
32019012
01329801
10456732";

    #[test]
    fn test_part_one() {
        let ans = 36;
        assert_eq!(ans, solve_part1(EXAMPLE));
    }
    #[test]
    fn test_part_two() {
        let ans = 81;
        assert_eq!(ans, solve_part2(EXAMPLE));
    }
}
