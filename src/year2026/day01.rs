use std::collections::HashMap;

use crate::load_input;
use anyhow::Result;

type Input = Vec<(i32, usize)>;

pub fn solve() -> Result<()> {
    let input = load_input(2026, 1)?;
    let start_parse = std::time::Instant::now();
    let parsed_input = parse(&input);
    let parse_time = start_parse.elapsed();
    let start = std::time::Instant::now();
    let part1 = solve_part1(&parsed_input);
    let p1 = start.elapsed();
    let start2 = std::time::Instant::now();
    let part2 = solve_part2(&parsed_input);
    let p2 = start2.elapsed();
    println!("Day 1 parsing took {} ns", parse_time.as_nanos());
    println!("Day 1 part 1: {} in {} ns", part1, p1.as_nanos());
    println!("Day 1 part 2: {} in {} ns", part2, p2.as_nanos());
    println!("Day 1 total {} μs", (parse_time + p1 + p2).as_micros());
    Ok(())
}

fn parse(input: &str) -> Input {
    let mut map = HashMap::with_capacity(500);

    input
        .lines()
        .map(|v| v.parse().expect("Couldn't parse value"))
        .for_each(|id| {
            map.entry(id).and_modify(|e| *e += 1).or_insert(1);
        });

    let mut val_tuples: Vec<(i32, usize)> = map.into_iter().collect();
    val_tuples.sort_unstable_by_key(|&a| a.1);
    val_tuples
}

fn solve_part1(input: &Input) -> i32 {
    input.iter().rev().take(3).map(|(v, _)| v).product()
}

fn solve_part2(input: &Input) -> i32 {
    input.iter().take(3).map(|(v, _)| v).product()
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
        let input = parse(EXAMPLE);
        let ans = 186276;
        assert_eq!(ans, solve_part1(&input));
    }
    #[test]
    fn test_part_two() {
        let input = parse(EXAMPLE);
        let ans = 193050;
        assert_eq!(ans, solve_part2(&input));
    }
}
