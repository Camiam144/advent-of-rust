use crate::{load_input, parse_grid_i32};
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

fn solve_part1(input: &str) -> i32 {
    // TODO: implementation
    let grid = parse_grid_i32(input);
    let mut trailhead_score = 0;

    for row in grid {
        for c in row {
            if c != 0 {
                continue;
            }
            // If we hit a trailhead, do the dfs
        }
    }
    0
}

fn solve_part2(input: &str) -> i32 {
    // TODO: implementation
    0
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
        let ans = 1;
        assert_eq!(ans, solve_part1(EXAMPLE));
    }
    #[test]
    fn test_part_two() {
        let ans = 1;
        assert_eq!(ans, solve_part2(EXAMPLE));
    }
}

