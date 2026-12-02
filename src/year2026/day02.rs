use std::collections::HashMap;

use crate::load_input;
use anyhow::Result;

type Input = Vec<char>;

pub fn solve() -> Result<()> {
    let input = load_input(2026, 2)?;
    let start_parse = std::time::Instant::now();
    let parsed_input = parse(&input);
    let parse_time = start_parse.elapsed();
    let start = std::time::Instant::now();
    let part1 = solve_part1(&parsed_input);
    let p1 = start.elapsed();
    let start2 = std::time::Instant::now();
    let part2 = solve_part2(&parsed_input);
    let p2 = start2.elapsed();
    let total = start_parse.elapsed();
    println!("Day 2 parsing: {} μs", parse_time.as_micros());
    println!("Day 2 part 1: {} in {} μs", part1, p1.as_micros());
    println!("Day 2 part 2: {} in {} μs", part2, p2.as_micros());
    println!("Day 2 total: {} μs", total.as_micros());
    Ok(())
}

const CHARLIST: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn parse(input: &str) -> Input {
    input.chars().filter(|c| c.is_ascii_alphabetic()).collect()
}

fn solve_part1(input: &Input) -> i32 {
    // This is pretty much the brute force way to simulate the program. There's
    // gotta be a way to build a lookup table/hashmap.
    // EX: r-o = 1, r-y = 2, v-y=3, etc.

    let mut steps = 0;
    let mut current_idx = 0;

    for target_waypoint in input {
        if target_waypoint == &CHARLIST[current_idx] {
            steps += CHARLIST.len();
            current_idx = steps % CHARLIST.len();
            continue;
        }

        while &CHARLIST[current_idx] != target_waypoint {
            steps += 1;
            current_idx = steps % CHARLIST.len();
        }
        // println!("Steps so far {}", steps);
    }

    steps as i32
}

fn solve_part2(input: &Input) -> i32 {
    // For this part we need to rearrange the program first and then run it.
    // Once I am done brute forcing it I can optimize it.
    // We always start on R
    // To maximize the length, we want to first get all the Rs,
    // So if we're on R, we want (in order): r,v,b,g,y,o
    // Next we'll be out of Rs, (assume we have a v): v,b,g,y,o
    // and so on and so forth.
    // Can we map the program to a hashmap because order no longer matters?

    let mut map = HashMap::with_capacity(input.len());

    for c in input {
        map.entry(*c).and_modify(|e| *e += 1).or_insert(1);
    }

    let mut current_idx = 0;
    let mut best_idx = current_idx;
    let mut best_char = CHARLIST[best_idx % CHARLIST.len()];
    let mut steps = 0;

    while !map.is_empty() {
        if let Some(num_steps) = map.remove(&best_char) {
            // Next best option is in the map, we get it
            // Also include the number of steps between our previous position
            // and the new position
            if best_idx == current_idx {
                steps += num_steps * CHARLIST.len();
            } else {
                let distance_from_change = (best_idx as i32 - current_idx as i32)
                    .rem_euclid(CHARLIST.len() as i32)
                    as usize;
                steps += distance_from_change;
                // If we moved we already counted those steps
                steps += (num_steps - 1) * CHARLIST.len();
            }
            // We know we got the best index so we're there
            current_idx = best_idx;
        } else {
            // Next best option isn't in the map, check next-next best.
            best_idx = ((best_idx as i32 - 1).rem_euclid(CHARLIST.len() as i32)) as usize;
            best_char = CHARLIST[best_idx];
        }
    }

    steps as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "obbvb";
    const EXAMPLE2: &str = "roygbv";
    const EXAMPLE3: &str = "vbgyor";
    const EXAMPLE4: &str = "vvvvvv";

    const P2_EXAMPLE: &str = "rybryb";
    const P2_EXAMPLE2: &str = "vrvbvg";
    const P2_EXAMPLE3: &str = "groovyyoyo";
    const P2_EXAMPLE4: &str = "roygbvroygbvroygbv";

    #[test]
    fn test_part_one() {
        let input = parse(EXAMPLE);
        let input2 = parse(EXAMPLE2);
        let input3 = parse(EXAMPLE3);
        let input4 = parse(EXAMPLE4);
        let ans = 16;
        let ans2 = 11;
        let ans3 = 30;
        let ans4 = 35;
        assert_eq!(ans, solve_part1(&input));
        assert_eq!(ans2, solve_part1(&input2));
        assert_eq!(ans3, solve_part1(&input3));
        assert_eq!(ans4, solve_part1(&input4));
    }
    #[test]
    fn test_part_two() {
        let input = parse(P2_EXAMPLE);
        let input2 = parse(P2_EXAMPLE2);
        let input3 = parse(P2_EXAMPLE3);
        let input4 = parse(P2_EXAMPLE4);
        let ans = 32;
        let ans2 = 33;
        let ans3 = 55;
        let ans4 = 103;
        assert_eq!(ans, solve_part2(&input));
        assert_eq!(ans2, solve_part2(&input2));
        assert_eq!(ans3, solve_part2(&input3));
        assert_eq!(ans4, solve_part2(&input4));
    }
}

