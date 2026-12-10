use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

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

            while let Some((p, steps)) = queue.pop_front() {
                if grid.get(&p).is_some_and(|&e| e == TARGET) {
                    subgrid_sum += steps;
                    break;
                }
                for dir in ORTHOGONAL {
                    let next_point = p + dir;

                    if let Some(val) = grid.get(&next_point)
                        && (*val != WALL)
                        && !seen.contains(&next_point)
                    {
                        queue.push_back((next_point, steps + 1));
                        seen.insert(next_point);
                    }
                }
            }
        }
        ans *= subgrid_sum;
    }
    ans
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct Node {
    pub arrangement: Vec<Point>,
    pub f_score: usize,
}

// Need this to turn BinaryHeap from a max heap to a min heap
impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        // don't need to compare points, that's not meaningful
        Some(self.cmp(other))
    }
}
impl Ord for Node {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.f_score.cmp(&self.f_score)
    }
}

/// Minimizes the total distance between two slices of Points. Let's not overcomplicate it and just
/// return the sum of the manhattan distances of the pairs as they will be paired for this problem.
fn heuristic(loc: &[Point], targets: &[Point]) -> usize {
    let distances = loc
        .iter()
        .zip(targets)
        .map(|(s, t)| s.manhattan(t) as usize);
    distances.max().unwrap()
}

fn solve_part2(input: &Input) -> usize {
    // For part 2, all robots follow the instructions simultaneously. Still need the minimum number
    // of instructions, but now you need to simultaneously solve all 3 robots instead of one at a
    // time. Can I still do a BFS but now I move all of the robots simultaneously and my seen list
    // becomes the space of all three robots at the same time? This seems like a friggin huge
    // problem space to solve so there must be a heuristic? Can I do something like A* where at
    // every step I prefer to move to the exit first? Let's try A*, I've never written A* before.
    // Instead of a queue I guess A* uses a min heap and also I need some heuristic function?
    // I'm using some AI to explain an A* implementation in general as I've never done it before,
    // but the specific implementation for this problem is my own. In this implementation I assume a
    // "Node" is actually a specific and unique combinations of (robot1, robot2, robot3)
    // For each point, we calculate a heuristic f(n) = g(n) + h(n) where g is the cost to get to the
    // current point and h is the estimated cost from here to the goal. Then when we push onto a min
    // heap we always explore the next node with the lowest estimated cost, saving expensive (and
    // likely bad) nodes for the end.
    let mut ans = 1;

    let mut prio_queue = BinaryHeap::new();
    // I also need a map to track the best g_score found for each point (cost to get here, lower is
    // better) in this case cost is the number of steps.
    let mut g_scores = HashMap::new();

    for grid in input.iter() {
        let mut subsum = 0;
        prio_queue.clear();
        g_scores.clear();
        // Because find_all scans left to right, top to bottom, and due to problem construction,
        // this should always result in [r1, r2, r3...] for starts and [t1, t2, t3...] for targets.
        let starts: Vec<Point> = grid.find_all(&START).collect();
        let targets: Vec<Point> = grid.find_all(&TARGET).collect();

        g_scores.insert(starts.clone(), 0);
        prio_queue.push(Node {
            arrangement: starts.clone(),
            f_score: heuristic(&starts, &targets),
        });
        // Now it should be pretty straightforward with some extra logic to broadcast
        while let Some(node) = prio_queue.pop() {
            // All robots must be simultaneously in their homes
            if node
                .arrangement
                .iter()
                .all(|p| grid.get(p).is_some_and(|&e| e == TARGET))
            {
                subsum += g_scores.get(&node.arrangement).unwrap();
                break;
            }

            for dir in ORTHOGONAL {
                let mut next_arrangement = Vec::new();
                // Broadcast new dir to all robots. If they would walk into a wall, don't move,
                // otherwise move to the new position.
                for p in &node.arrangement {
                    if grid.get(&(*p + dir)).is_some_and(|&e| e != WALL) {
                        next_arrangement.push(*p + dir);
                    } else {
                        next_arrangement.push(*p)
                    }
                }
                // This should always work I think?
                let current_g = g_scores.get(&node.arrangement).unwrap() + 1;
                // If we haven't seen the next arrangement, or we found a better way to get there
                // replace the score for the next arrangement and push the next arrangement into the list.
                if current_g < *g_scores.get(&next_arrangement).unwrap_or(&usize::MAX) {
                    g_scores.insert(next_arrangement.clone(), current_g);
                    let f = current_g + heuristic(&next_arrangement, &targets);
                    prio_queue.push(Node {
                        arrangement: next_arrangement,
                        f_score: f,
                    });
                }
            }
        }
        ans *= subsum;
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
