use core::num;
use std::collections::{HashMap, HashSet, VecDeque};

use crate::load_input;
use anyhow::Result;

type Input = HashMap<usize, Vec<usize>>;

pub fn solve() -> Result<()> {
    let input = load_input(2026, 6)?;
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
    println!("Day 6 parsing: {} μs", parse_time.as_micros());
    println!("Day 6 part 1: {} in {} μs", part1, p1.as_micros());
    println!("Day 6 part 2: {} in {} μs", part2, p2.as_micros());
    println!("Day 6 total: {} μs", total.as_micros());
    Ok(())
}

fn parse(input: &str) -> Input {
    // Start with a simple parse
    let mut map: HashMap<usize, Vec<usize>> = HashMap::new();

    for l in input.lines() {
        let (light_str, conns_str) = l.split_once("-").expect("Couldn't parse line");
        let light: usize = light_str.parse().unwrap();
        let conns: Vec<usize> = conns_str
            .split(",")
            .map(|e| e.parse().expect("Couldn't parse number"))
            .collect();

        // Put each reverse entry into the list
        for c in &conns {
            map.entry(*c)
                .and_modify(|v| v.extend_from_slice(&[light]))
                .or_insert(vec![light]);
        }
        // Put entry into list
        map.entry(light)
            .and_modify(|v| v.extend_from_slice(&conns))
            .or_insert(conns);
    }

    map
}

fn bfs_p1(
    input: &Input,
    start: usize,
    queue: &mut VecDeque<(usize, usize)>,
    visited: &mut HashMap<usize, usize>,
) -> f32 {
    queue.push_back((start, 0));

    while let Some((curr, len)) = queue.pop_front() {
        if visited.contains_key(&curr) {
            continue;
        }
        visited.insert(curr, len);

        // Any potential middle must have 4 connections
        if let Some(conns) = input.get(&curr)
            && conns.len() == 4
        {
            for next in conns {
                if !visited.contains_key(next) {
                    queue.push_back((*next, len + 1));
                }
            }
        }
    }
    // Calc average distance
    if visited.is_empty() {
        0.0
    } else {
        visited.values().sum::<usize>() as f32 / visited.len() as f32
    }
}

fn solve_part1(input: &Input) -> usize {
    // To find the center of the grid, we need to find the node with the lowest
    // average shortest path length to *all* other nodes. This is a BFS from every
    // node to every node. There might be some way to shorten this.
    //
    // Both the visited set and the avg distance tracker could be done via arrays
    // buffer is (current light, next light, total path length)
    let mut buffer: VecDeque<(usize, usize)> = VecDeque::new();
    let mut visited: HashMap<usize, usize> = HashMap::new();

    let mut middle_light = 0;
    let mut min_avg = f32::MAX;

    for light in input.keys() {
        // We know the center light must have 4 connections as the problem setup
        // is a square grid.
        if input.get(light).is_some_and(|conns| conns.len() < 4) {
            continue;
        }
        buffer.clear();
        visited.clear();
        let avg_dist = bfs_p1(input, *light, &mut buffer, &mut visited);
        if avg_dist < min_avg {
            min_avg = avg_dist;
            middle_light = *light;
        }
        // avg_distances.insert(*light, avg_dist);
    }

    middle_light
}

fn solve_part2(input: &Input) -> i32 {
    // TODO: implementation
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn test_part_one() {
        let input = parse(EXAMPLE);
        let ans = 6;
        assert_eq!(ans, solve_part1(&input));
    }
    #[test]
    fn test_part_two() {
        let input = parse(EXAMPLE);
        let ans = 1;
        assert_eq!(ans, solve_part2(&input));
    }
}

