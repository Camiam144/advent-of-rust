use std::collections::HashMap;

use crate::load_input;
use anyhow::Result;

pub fn solve() -> Result<()> {
    let input = load_input(2024, 11)?;
    let start = std::time::Instant::now();
    let part1 = solve_part1(&input);
    let p1 = std::time::Instant::now();
    println!(
        "Day 11 part 1: {} in {} μs",
        part1,
        (p1 - start).as_micros()
    );
    let start2 = std::time::Instant::now();
    let part2 = solve_part2(&input);
    let p2 = std::time::Instant::now();
    println!(
        "Day 11 part 2: {} in {} μs",
        part2,
        (p2 - start2).as_micros()
    );
    Ok(())
}

/// Some flavor of memoization or something for speed
fn solve_stone(stone: usize, blinks: usize, seen: &mut HashMap<(usize, usize), usize>) -> usize {
    // We need to track what stones we've seen, how many blinks remain, and how
    // many stones that ends up being with that many blinks remaining. like if
    // we have a stone with value 1, we know with 1 blink left that's 1 stone,
    // with 2 blinks left that's 2 stones, with 3 blinks left that's 4 stones, etc.
    // 1 -> 2024 -> 20 24 -> 2 0 2 4 -> etc.

    // Termination conditions, either no blinks or we've seen the result before.
    if blinks == 0 {
        return 1;
    } else if let Some(val) = seen.get(&(stone, blinks)) {
        return *val;
    }

    // Not yet terminated, apply the appropriate rule and then do the recursion.
    let num_stones = if stone == 0 {
        solve_stone(1, blinks - 1, seen)
    } else if let num_digits = (stone.ilog10() + 1)
        && num_digits % 2 == 0
    {
        let left_half = stone / 10usize.pow(num_digits / 2);
        let right_half = stone % 10usize.pow(num_digits / 2);
        solve_stone(left_half, blinks - 1, seen) + solve_stone(right_half, blinks - 1, seen)
    } else {
        solve_stone(stone * 2024, blinks - 1, seen)
    };

    // Now we know how many stones we get for this specific (stone, blinks) combo
    seen.insert((stone, blinks), num_stones);
    num_stones
}

fn solve_part1(input: &str) -> usize {
    // TODO: implementation
    let init_stones: Vec<usize> = input
        .split_ascii_whitespace()
        .map(|s| s.parse().expect("Couldn't parse number"))
        .collect();

    let num_blinks: usize = 25;

    // For each blink we iterate through each stone, apply the rules, and collect
    // the result in a new vector.
    // let mut stones = init_stones.clone();
    //
    // for _ in 0..num_blinks {
    //     let mut temp_stones: Vec<usize> = Vec::with_capacity(stones.len() * 2);
    //     // Apply the rules
    //     for stone in stones.iter() {
    //         if *stone == 0 {
    //             temp_stones.push(1);
    //         } else if let num_digits = (stone.ilog10() + 1)
    //             && num_digits % 2 == 0
    //         {
    //             let left_half = stone / 10usize.pow(num_digits / 2);
    //             let right_half = stone % 10usize.pow(num_digits / 2);
    //             temp_stones.push(left_half);
    //             temp_stones.push(right_half);
    //         } else {
    //             temp_stones.push(stone * 2024);
    //         }
    //     }
    //     stones = temp_stones.clone();
    // }
    //
    // stones.len()
    let mut num_stones = 0;
    let mut seen: HashMap<(usize, usize), usize> = HashMap::new();
    for stone in init_stones.iter() {
        num_stones += solve_stone(*stone, num_blinks, &mut seen);
    }
    num_stones
}

fn solve_part2(input: &str) -> usize {
    // TODO: implementation
    let init_stones: Vec<usize> = input
        .split_ascii_whitespace()
        .map(|s| s.parse().expect("Couldn't parse number"))
        .collect();

    let num_blinks = 75;

    // Just letting the naive solution rip takes too long, need a memoization
    // solution.
    let mut num_stones = 0;
    let mut seen: HashMap<(usize, usize), usize> = HashMap::with_capacity(5000);
    for stone in init_stones.iter() {
        num_stones += solve_stone(*stone, num_blinks, &mut seen);
    }
    num_stones
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "125 17";

    #[test]
    fn test_part_one() {
        let ans = 55312;
        assert_eq!(ans, solve_part1(EXAMPLE));
    }
    // #[test]
    // fn test_part_two() {
    //     let ans = 1;
    //     assert_eq!(ans, solve_part2(EXAMPLE));
    // }
}
