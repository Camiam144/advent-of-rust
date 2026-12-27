use crate::{
    DisjointSet,
    grid::Grid,
    load_input,
    point::{DOWN, LEFT, ORTHOGONAL, Point, RIGHT, UP},
};
use anyhow::Result;
use itertools::izip;

type Input = Grid<u8>;

pub fn solve() -> Result<()> {
    let input = load_input(2026, 9)?;
    let start_parse = std::time::Instant::now();
    let mut parsed_input = parse(&input);
    let parse_time = start_parse.elapsed();
    let start = std::time::Instant::now();
    let part1 = solve_part1(&mut parsed_input);
    let p1 = start.elapsed();
    let start2 = std::time::Instant::now();
    let part2 = solve_part2(&mut parsed_input);
    let p2 = start2.elapsed();
    let total = start_parse.elapsed();
    println!("Day 9 parsing: {} μs", parse_time.as_micros());
    println!("Day 9 part 1: {} in {} μs", part1, p1.as_micros());
    println!("Day 9 part 2: {} in {} μs", part2, p2.as_micros());
    println!("Day 9 total: {} μs", total.as_micros());
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum EdgeState {
    Blocked,
    Open,
    Connected,
    #[default]
    Unknown,
}

fn make_forced(grid: &mut Grid<u8>) {
    let mut changed: bool = true;

    while changed {
        changed = false;
        for y in 0..grid.height {
            for x in 0..grid.width {
                let this_point = Point {
                    x: x as i32,
                    y: y as i32,
                };
                if grid.get(&this_point).is_some_and(|&e| e != b'.') {
                    continue;
                }
                // Not sure how to do this neatly.
                // If two paths are blocked, I must connect to the two remaining paths.
                // If exactly two paths are available, I must connect to those paths regardless of
                // how many other paths are open.
                let mut edges = [EdgeState::Unknown; 4];
                for (edge, dir) in izip!(edges.iter_mut(), ORTHOGONAL) {
                    let new_point = this_point + dir;
                    if let Some(next_val) = grid.get(&new_point) {
                        match next_val {
                            b'.' => {
                                *edge = EdgeState::Open;
                            }
                            b'|' | b'7' | b'F' if dir == UP => {
                                *edge = EdgeState::Connected;
                            }
                            b'|' | b'J' | b'L' if dir == DOWN => {
                                *edge = EdgeState::Connected;
                            }
                            b'J' | b'7' | b'-' if dir == RIGHT => {
                                *edge = EdgeState::Connected;
                            }
                            b'L' | b'F' | b'-' if dir == LEFT => {
                                *edge = EdgeState::Connected;
                            }
                            b'#' => {
                                *edge = EdgeState::Blocked;
                            }
                            _ => {
                                // Hit an existing trace in a invalid direction
                                *edge = EdgeState::Blocked;
                            }
                        }
                    } else {
                        // If we hit this, grid.get() returned None -> out of bounds
                        *edge = EdgeState::Blocked;
                    }
                }
                // If exactly 2 paths are known, I must connect them
                if edges.iter().filter(|&&b| b == EdgeState::Connected).count() == 2 {
                    let this_val = grid.get_mut(&this_point).unwrap();
                    match edges {
                        [EdgeState::Connected, _, _, EdgeState::Connected] => {
                            *this_val = b'J';
                            changed = true;
                        }
                        [EdgeState::Connected, EdgeState::Connected, _, _] => {
                            *this_val = b'L';
                            changed = true;
                        }
                        [_, _, EdgeState::Connected, EdgeState::Connected] => {
                            *this_val = b'7';
                            changed = true;
                        }
                        [_, EdgeState::Connected, EdgeState::Connected, _] => {
                            *this_val = b'F';
                            changed = true;
                        }
                        [_, EdgeState::Connected, _, EdgeState::Connected] => {
                            *this_val = b'-';
                            changed = true;
                        }
                        [EdgeState::Connected, _, EdgeState::Connected, _] => {
                            *this_val = b'|';
                            changed = true;
                        }
                        _ => {}
                    }
                    continue;
                }
                // If two paths are blocked, I must connect to the two remaining paths.
                let this_val = grid.get_mut(&this_point).unwrap();
                match edges {
                    [_, EdgeState::Blocked, EdgeState::Blocked, _] => {
                        *this_val = b'J';
                        changed = true;
                    }
                    [EdgeState::Blocked, EdgeState::Blocked, _, _] => {
                        *this_val = b'7';
                        changed = true;
                    }
                    [_, _, EdgeState::Blocked, EdgeState::Blocked] => {
                        *this_val = b'L';
                        changed = true;
                    }
                    [EdgeState::Blocked, _, _, EdgeState::Blocked] => {
                        *this_val = b'F';
                        changed = true;
                    }
                    [_, EdgeState::Blocked, _, EdgeState::Blocked] => {
                        *this_val = b'|';
                        changed = true;
                    }
                    [EdgeState::Blocked, _, EdgeState::Blocked, _] => {
                        *this_val = b'-';
                        changed = true;
                    }
                    _ => {}
                }
            }
        }
    }
}

fn parse(input: &str) -> Input {
    let mut grid = Grid::new_from_str(input);
    // I need to make all forced moves for part 1 and then also for part 2 so might as well do it
    // in the parsing function.

    make_forced(&mut grid);

    grid
}

fn calc_print_time(grid: &Grid<u8>) -> usize {
    let mut total_us = 0;
    for y in 0..grid.height as i32 {
        for x in 0..grid.width as i32 {
            let base_time = match grid.get(&Point { x, y }) {
                Some(b'|') => 2,
                Some(b'-') => 3,
                Some(b'F') => 5,
                Some(b'7') => 7,
                Some(b'L') => 11,
                Some(b'J') => 13,
                _ => 0,
            };
            total_us += base_time * (1 + x as usize * 1000 + y as usize);
        }
    }
    total_us
}

fn solve_part1(input: &mut Input) -> usize {
    calc_print_time(input)
}

fn solve_part2(input: &mut Input) -> usize {
    // We need to form 1 big circuit. Apparently DFS or BFS takes too long but using a disjoint
    // union will work.
    let mut djs = DisjointSet::new(input.width * input.height);
    let mut max_loop_size: usize = 0;
    // I need to run through every existing trace and assign to a set, also an unknown trace that
    // connects to the end of an existing trace must belong to the current set
    for y in 0..input.height {
        for x in 0..input.width {
            let this_point = Point {
                x: x as i32,
                y: y as i32,
            };
            let this_idx = x + y * input.width;
            let Some(this_val) = input.get(&this_point) else {
                continue;
            };
            if *this_val != b'#' {
                max_loop_size += 1;
            }
            for dir in ORTHOGONAL {
                let new_point = this_point + dir;
                if let Some(next_val) = input.get(&new_point)
                    && *next_val != b'#'
                {
                    let next_idx = new_point.x as usize + new_point.y as usize * input.width;
                    match this_val {
                        b'|' | b'7' | b'F' if dir == DOWN => {
                            djs.union(this_idx, next_idx);
                        }
                        b'|' | b'J' | b'L' if dir == UP => {
                            djs.union(this_idx, next_idx);
                        }
                        b'J' | b'7' | b'-' if dir == LEFT => {
                            djs.union(this_idx, next_idx);
                        }
                        b'L' | b'F' | b'-' if dir == RIGHT => {
                            djs.union(this_idx, next_idx);
                        }
                        b'#' => {}
                        _ => {}
                    }
                }
            }
        }
    }
    // TODO this is really ugly
    let mut changed: bool = true;

    while changed {
        changed = false;
        for y in 0..input.height {
            for x in 0..input.width {
                let this_point = Point {
                    x: x as i32,
                    y: y as i32,
                };
                if input.get(&this_point).is_none_or(|&e| e != b'.') {
                    continue;
                }
                let this_idx = this_point.x as usize + this_point.y as usize * input.width;
                // Not sure how to do this neatly.
                // If two paths are blocked, I must connect to the two remaining paths.
                // If exactly two paths are connected, I must connect to those paths regardless of
                // how many other paths are open.
                let mut edges = [EdgeState::Unknown; 4];
                for (edge, dir) in izip!(edges.iter_mut(), ORTHOGONAL) {
                    let new_point = this_point + dir;
                    let next_val = input.get(&new_point).unwrap_or(&b'#'); // Return a wall if we're out of bounds
                    match next_val {
                        b'.' => {
                            let next_idx =
                                new_point.x as usize + new_point.y as usize * input.width;
                            let this_size = djs.find(this_idx);
                            if djs.is_connected(this_idx, next_idx)
                                && djs.size[this_size] < max_loop_size
                            {
                                *edge = EdgeState::Blocked;
                            } else {
                                *edge = EdgeState::Open;
                            }
                        }
                        b'|' | b'7' | b'F' if dir == UP => {
                            *edge = EdgeState::Connected;
                        }
                        b'|' | b'J' | b'L' if dir == DOWN => {
                            *edge = EdgeState::Connected;
                        }
                        b'J' | b'7' | b'-' if dir == RIGHT => {
                            *edge = EdgeState::Connected;
                        }
                        b'L' | b'F' | b'-' if dir == LEFT => {
                            *edge = EdgeState::Connected;
                        }
                        b'#' => {
                            *edge = EdgeState::Blocked;
                        }
                        _ => {
                            // Hit an existing trace in a invalid direction
                            *edge = EdgeState::Blocked;
                        }
                    }
                }
                // Go through the edges and join to the djs if we update something
                let [up, right, down, left] = edges;
                if (up == EdgeState::Blocked && down == EdgeState::Blocked)
                    || (left == EdgeState::Connected && right == EdgeState::Connected)
                {
                    *input.get_mut(&this_point).unwrap() = b'-';
                    changed = true;
                    for dir in [LEFT, RIGHT] {
                        let new_point = this_point + dir;
                        let next_idx = new_point.x as usize + new_point.y as usize * input.width;
                        djs.union(this_idx, next_idx);
                    }
                } else if (up == EdgeState::Connected && down == EdgeState::Connected)
                    || (left == EdgeState::Blocked && right == EdgeState::Blocked)
                {
                    *input.get_mut(&this_point).unwrap() = b'|';
                    changed = true;
                    for dir in [UP, DOWN] {
                        let new_point = this_point + dir;
                        let next_idx = new_point.x as usize + new_point.y as usize * input.width;
                        djs.union(this_idx, next_idx);
                    }
                } else if (up == EdgeState::Connected && right == EdgeState::Connected)
                    || (left == EdgeState::Blocked && down == EdgeState::Blocked)
                {
                    *input.get_mut(&this_point).unwrap() = b'L';
                    changed = true;
                    for dir in [UP, RIGHT] {
                        let new_point = this_point + dir;
                        let next_idx = new_point.x as usize + new_point.y as usize * input.width;
                        djs.union(this_idx, next_idx);
                    }
                } else if (up == EdgeState::Connected && left == EdgeState::Connected)
                    || (down == EdgeState::Blocked && right == EdgeState::Blocked)
                {
                    *input.get_mut(&this_point).unwrap() = b'J';
                    changed = true;
                    for dir in [UP, LEFT] {
                        let new_point = this_point + dir;
                        let next_idx = new_point.x as usize + new_point.y as usize * input.width;
                        djs.union(this_idx, next_idx);
                    }
                } else if (right == EdgeState::Connected && down == EdgeState::Connected)
                    || (left == EdgeState::Blocked && up == EdgeState::Blocked)
                {
                    *input.get_mut(&this_point).unwrap() = b'F';
                    changed = true;
                    for dir in [RIGHT, DOWN] {
                        let new_point = this_point + dir;
                        let next_idx = new_point.x as usize + new_point.y as usize * input.width;
                        djs.union(this_idx, next_idx);
                    }
                } else if (left == EdgeState::Connected && down == EdgeState::Connected)
                    || (right == EdgeState::Blocked && up == EdgeState::Blocked)
                {
                    *input.get_mut(&this_point).unwrap() = b'7';
                    changed = true;
                    for dir in [LEFT, DOWN] {
                        let new_point = this_point + dir;
                        let next_idx = new_point.x as usize + new_point.y as usize * input.width;
                        djs.union(this_idx, next_idx);
                    }
                }
            }
        }
    }
    calc_print_time(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "F-7
|#|
L-J";

    const EXAMPLE_1: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    #[test]
    fn test_part_one() {
        for (ex, ans) in [(EXAMPLE, 50104), (EXAMPLE_1, 1853455)] {
            let mut input = parse(ex);
            assert_eq!(ans, solve_part1(&mut input));
        }
    }
    #[test]
    fn test_part_two() {
        let mut input = parse(EXAMPLE_1);
        let ans = 2663193;
        assert_eq!(ans, solve_part2(&mut input));
    }
}
