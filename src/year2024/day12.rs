use std::collections::{HashSet, VecDeque};

use crate::{load_input, parse_grid_char};
use anyhow::Result;

pub fn solve() -> Result<()> {
    let input = load_input(2024, 12)?;
    let start = std::time::Instant::now();
    let part1 = solve_part1(&input);
    let p1 = std::time::Instant::now();
    println!(
        "Day 12 part 1: {} in {} μs",
        part1,
        (p1 - start).as_micros()
    );
    let start2 = std::time::Instant::now();
    let part2 = solve_part2(&input);
    let p2 = std::time::Instant::now();
    println!(
        "Day 12 part 2: {} in {} μs",
        part2,
        (p2 - start2).as_micros()
    );
    Ok(())
}

fn get_perim_area(
    puzz: &[Vec<char>],
    coord: (usize, usize),
    visited: &mut HashSet<(usize, usize)>,
) -> (usize, usize) {
    let mut perim = 0;
    let region = puzz[coord.1][coord.0];

    let mut bfs_deq: VecDeque<(usize, usize)> = VecDeque::new();
    let mut area: HashSet<(usize, usize)> = HashSet::new();

    bfs_deq.push_back(coord);
    // Do the bfs "flood fill"
    while let Some((x, y)) = bfs_deq.pop_front() {
        if area.contains(&(x, y)) {
            continue;
        }

        // Current move is valid and we haven't been here yet
        area.insert((x, y));
        visited.insert((x, y));

        // Check 4 surrounding squares
        let udlr = [
            (x, y.wrapping_sub(1)),
            (x, y + 1),
            (x.wrapping_sub(1), y),
            (x + 1, y),
        ];
        for (dx, dy) in udlr {
            if area.contains(&(dx, dy)) {
                continue;
            }
            if let Some(row) = puzz.get(dy) {
                if let Some(val) = row.get(dx) {
                    // Next Move is valid
                    // If it's different from our current region, add the perimeter
                    // But don't enqueue as we can't travel there
                    if *val != region {
                        perim += 1;
                        continue;
                    } else {
                        // It's the same as the current region and we haven't been there
                        bfs_deq.push_back((dx, dy));
                    }
                } else {
                    perim += 1;
                }
            } else {
                perim += 1;
            }
        }
    }

    (perim, area.len())
}

fn solve_part1(input: &str) -> usize {
    let grid = parse_grid_char(input);
    let mut total = 0;
    // println!("{:?}", grid);

    // I think this is basically a flood-fill for each different region.
    // Can we iterate over every cell in the grid, check if we've already covered
    // it, and if not, do the flood fill? Area is just number of cells seen, perimeter
    // is number of cells we try but can't get to.
    //
    // I bet part 2 is going to be something like "don't count overlapping perimeters..."
    let mut seen: HashSet<(usize, usize)> = HashSet::with_capacity(grid.len() * grid[0].len());

    for (y, row) in grid.iter().enumerate() {
        for (x, _) in row.iter().enumerate() {
            if !seen.contains(&(x, y)) {
                let (perim, area) = get_perim_area(&grid, (x, y), &mut seen);
                total += perim * area;
            }
        }
    }

    total
}

/// For p2 we can walk the perimeter of the shape, calculate vertices by the number
/// of turns we have to make, and calculate area by the shoelace theorem. We technically
/// could also use this for p1 but use the total number of steps we take walking the perimeter
/// instead of the number of vertices.
fn get_p2_answer(
    puzz: &[Vec<char>],
    coord: (usize, usize),
    outer_seen: &mut HashSet<(usize, usize)>,
) -> usize {
    let mut vertices: Vec<(usize, usize)> = Vec::with_capacity(1000);
    let region = puzz[coord.1][coord.0];
    let max_y = puzz.len() as i32;
    let max_x = puzz[0].len() as i32;

    // Which direction we're currently moving
    let dirs = ['d', 'l', 'u', 'r'];
    let dxdy: [(i32, i32); 4] = [(0, 1), (-1, 0), (0, -1), (1, 0)];
    // We will always enter our region at the top-leftmost vertex due to how
    // we trace the grid, so to walk it counter-clockwise we can start by moving down.
    // We will pretend we have our right hand touching the edge of the shape, and
    // as we walk we must always have our right hand touching the edge.
    // We try to take a step forward. Every "step" we take, we try
    // to turn right, if we can't, we try to go straight, if we still can't,
    // then we have to turn left.
    // We stop walking when we reenter our start coord in the same direction we
    // started from.

    let initial_dir = 'd';
    let mut curr_dir = 'd';
    let mut curr_coord = (coord.0 as i32, coord.1 as i32);

    let mut turn_idx = 0;
    let mut curr_dur = dirs[turn_idx % dirs.len()];

    // We know we entered at a vertex
    vertices.push(coord);

    // Try to turn right.
    turn_idx = (turn_idx + 1) % 4;
    let next_right_dxdy = dxdy[turn_idx];
    let next_right_dir = dirs[turn_idx];
    let next_coord = (
        curr_coord.0 + next_right_dxdy.0,
        curr_coord.1 + next_right_dxdy.1,
    );

    if next_coord.0 > 0 && next_coord.0 < max_x && next_coord.1 > 0 && next_coord.1 < max_y {
        // Next right is within the grid
        if puzz[next_coord.1 as usize][next_coord.0 as usize] == region {
            // We have a legal right turn, this means we walked past a vertex, take the step
            vertices.push((curr_coord.0 as usize, curr_coord.1 as usize));
            curr_coord = next_coord;
            curr_dur = next_right_dir;
        }
    }

    0
}

fn solve_part2(input: &str) -> usize {
    // For this part we need the number of sides times the area instead of the
    // perimeter times the area. Instead of a flood-fill algorithim we can walk
    // the perimeter and track the vertices (num edges = num vertices) and calculate
    // the area using the shoelace formula.
    let grid = parse_grid_char(input);
    let mut total = 0;
    let mut seen: HashSet<(usize, usize)> = HashSet::with_capacity(grid.len() * grid[0].len());

    for (y, row) in grid.iter().enumerate() {
        for (x, _) in row.iter().enumerate() {
            if !seen.contains(&(x, y)) {
                let ans = get_perim_area(&grid, (x, y), &mut seen);
                // total += ans;
            }
        }
    }

    total
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "RRRRIICCFF
RRRRIICCCF
VVRRRCCFFF
VVRCCCJFFF
VVVVCJJCFE
VVIVCCJJEE
VVIIICJJEE
MIIIIIJJEE
MIIISIJEEE
MMMISSJEEE";

    #[test]
    fn test_part_one() {
        let ans = 1930;
        assert_eq!(ans, solve_part1(EXAMPLE));
    }
    #[test]
    fn test_part_two() {
        let ans = 1206;
        assert_eq!(ans, solve_part2(EXAMPLE));
    }
}
