use std::collections::HashMap;

use crate::load_input;
use anyhow::Result;

pub fn solve() -> Result<()> {
    let input = load_input(2026, 1)?;
    let start = std::time::Instant::now();
    let part1 = solve_part1(&input);
    let p1 = start.elapsed();
    println!("Day 1 part 1: {} in {} μs", part1, p1.as_micros());
    let start2 = std::time::Instant::now();
    let part2 = solve_part2(&input);
    let p2 = start2.elapsed();
    println!("Day 1 part 2: {} in {} μs", part2, p2.as_micros());
    Ok(())
}

fn solve_part1(input: &str) -> i32 {
    let vals: Vec<i32> = input
        .lines()
        .map(|v| v.parse().expect("Couldn't parse value"))
        .collect();

    let mut map = HashMap::new();

    for v in vals {
        map.entry(v).and_modify(|e| *e += 1).or_insert(1);
    }

    let mut val_tuples: Vec<(i32, usize)> = map.into_iter().collect();
    val_tuples.sort_unstable_by_key(|a| std::cmp::Reverse(a.1));

    val_tuples[0].0 * val_tuples[1].0 * val_tuples[2].0
}

fn solve_part2(input: &str) -> i32 {
    let vals: Vec<i32> = input
        .lines()
        .map(|v| v.parse().expect("Couldn't parse value"))
        .collect();

    let mut map = HashMap::new();

    for v in vals {
        map.entry(v).and_modify(|e| *e += 1).or_insert(1);
    }

    let mut val_tuples: Vec<(i32, usize)> = map.into_iter().collect();
    val_tuples.sort_unstable_by_key(|a| a.1);

    val_tuples[0].0 * val_tuples[1].0 * val_tuples[2].0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn test_part_one() {
        let ans = 186276;
        assert_eq!(ans, solve_part1(EXAMPLE));
    }
    #[test]
    fn test_part_two() {
        let ans = 193050;
        assert_eq!(ans, solve_part2(EXAMPLE));
    }
}
