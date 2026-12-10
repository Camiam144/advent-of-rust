use std::collections::{HashSet, VecDeque};

use crate::{
    grid::Grid,
    load_input,
    point::{ORTHOGONAL, Point},
};
use anyhow::Result;

type Input = Vec<Grid<u8>>;

pub fn solve() -> Result<()> {
    let input = load_input(2026, 10)?;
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
    println!("Day 10 parsing: {} μs", parse_time.as_micros());
    println!("Day 10 part 1: {} in {} μs", part1, p1.as_micros());
    println!("Day 10 part 2: {} in {} μs", part2, p2.as_micros());
    println!("Day 10 total: {} μs", total.as_micros());
    Ok(())
}

fn parse(input: &str) -> Input {
    let mut gridvec = Vec::new();

    for chunk in input.split("\n\n") {
        gridvec.push(Grid::new_from_str(chunk));
    }

    gridvec
}

const WALL: u8 = b'#';
const START: u8 = b'@';
const TARGET: u8 = b'S';
const EMPTY: u8 = b'.';

fn solve_part1(input: &Input) -> usize {
    // Going to use a simple bfs. No way this will bite me for part 2.
    let mut ans = 1;

    let mut seen: HashSet<Point> = HashSet::with_capacity(1000);
    let mut queue = VecDeque::with_capacity(1000);

    for grid in input {
        let mut subgrid_sum = 0;
        for start in grid.find_all(&START) {
            seen.clear();
            queue.clear();
            // Go through every robot and bfs to the finish.
            queue.push_back((start, 0));

            'bfs: while let Some((p, steps)) = queue.pop_front() {
                if seen.contains(&p) {
                    continue;
                }
                seen.insert(p);
                let curr_step = steps + 1;
                for dir in ORTHOGONAL {
                    let next_point = p + dir;

                    match grid.get(&next_point) {
                        Some(&TARGET) => {
                            subgrid_sum += curr_step;
                            break 'bfs;
                        }
                        Some(&EMPTY) if !seen.contains(&next_point) => {
                            queue.push_back((next_point, curr_step));
                        }
                        _ => {}
                    }
                }
            }
        }
        ans *= subgrid_sum;
    }
    ans
}

fn solve_part2(input: &Input) -> usize {
    // For part 2, all robots follow the instructions simultaneously. Still need the minimum number
    // of instructions, but now you need to simultaneously solve all 3 robots instead of one at a
    // time. Can I still do a BFS but now I move all of the robots simultaneously and my seen list
    // becomes the space of all three robots at the same time? This seems like a friggin huge
    // problem space to solve so there must be a heuristic? Can I do something like A* where at
    // every step I prefer to move to the exit first? Let's try A*, I've never written A* before.
    let mut ans = 1;

    let mut seen: HashSet<(Point, Point, Point, usize)> = HashSet::with_capacity(1000);
    let mut queue: VecDeque<(Point, usize)> = VecDeque::with_capacity(1000);

    for grid in input {
        seen.clear();
        queue.clear();
        let starts = grid.find_all(&START);
    }

    ans
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

    #[test]
    fn test_part_one() {
        let input = parse(EXAMPLE);
        let ans = 48384;
        assert_eq!(ans, solve_part1(&input));
    }
    #[test]
    fn test_part_two() {
        let input = parse(EXAMPLE);
        let ans = 21 * 16 * 34;
        assert_eq!(ans, solve_part2(&input));
    }
}
