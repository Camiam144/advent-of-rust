use crate::{
    grid::Grid, load_input, point::DOWN, point::LEFT, point::ORTHOGONAL, point::Point,
    point::RIGHT, point::UP,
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

fn parse(input: &str) -> Input {
    let mut grid = Grid::new_from_str(input);
    // I need the output of part 1 for part 2 so move all of this into the parse function.
    // I think this is pretty straightforward. Run over the point-by-point, fill in everything that
    // is constrained, and repeat until the grid is unchanged. Then calc the printing time.
    // If a slot only has 1 or 2 valid openings, determine the valid character. If there are 3 or 4
    // valid openings, we need to skip it for now.
    //
    // TODO: To speed this up, we can iterate over the whole grid the first time and create a list of
    // points that are unknown, and then for the subsequent passes just iterate over the list of
    // unknowns until they stop changing.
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
                // What's the logic to determine connections?
                // If two paths are blocked, I must connect to the two remaining paths.
                // If exactly two paths are available, I must connect to those paths regardless of
                // how many other paths are open.
                // U R D L
                let mut good = [false; 4];
                let mut blocked = [true; 4];
                for (block, g, dir) in izip!(blocked.iter_mut(), good.iter_mut(), ORTHOGONAL) {
                    let new_point = this_point + dir;
                    if let Some(next_val) = grid.get(&new_point) {
                        match next_val {
                            b'.' => {
                                *block = false;
                            }
                            b'|' if dir == UP || dir == DOWN => {
                                *block = false;
                                *g = true;
                            }
                            b'-' if dir == LEFT || dir == RIGHT => {
                                *block = false;
                                *g = true;
                            }
                            b'J' if dir == RIGHT || dir == DOWN => {
                                *block = false;
                                *g = true;
                            }
                            b'7' if dir == RIGHT || dir == UP => {
                                *block = false;
                                *g = true;
                            }
                            b'L' if dir == LEFT || dir == DOWN => {
                                *block = false;
                                *g = true;
                            }
                            b'F' if dir == LEFT || dir == UP => {
                                *block = false;
                                *g = true;
                            }
                            b'#' => {}
                            _ => {}
                        }
                    }
                }
                // If exactly 2 paths are known, I must connect them
                // U R D L
                if good.iter().filter(|&&b| b).count() == 2 {
                    let this_val = grid.get_mut(&this_point).unwrap();
                    match good {
                        [true, false, false, true] => {
                            *this_val = b'J';
                            changed = true;
                        }
                        [true, true, false, false] => {
                            *this_val = b'L';
                            changed = true;
                        }
                        [false, false, true, true] => {
                            *this_val = b'7';
                            changed = true;
                        }
                        [false, true, true, false] => {
                            *this_val = b'F';
                            changed = true;
                        }
                        [false, true, false, true] => {
                            *this_val = b'-';
                            changed = true;
                        }
                        [true, false, true, false] => {
                            *this_val = b'|';
                            changed = true;
                        }
                        _ => {}
                    }
                    continue;
                }
                // U, R, D, L
                // If two paths are blocked, I must connect to the two remaining paths.
                let this_val = grid.get_mut(&this_point).unwrap();
                match blocked {
                    [false, true, true, false] => {
                        *this_val = b'J';
                        changed = true;
                    }
                    [true, true, false, false] => {
                        *this_val = b'7';
                        changed = true;
                    }
                    [false, false, true, true] => {
                        *this_val = b'L';
                        changed = true;
                    }
                    [true, false, false, true] => {
                        *this_val = b'F';
                        changed = true;
                    }
                    [false, true, false, true] => {
                        *this_val = b'|';
                        changed = true;
                    }
                    [true, false, true, false] => {
                        *this_val = b'-';
                        changed = true;
                    }
                    _ => {}
                }
            }
        }
    }

    grid
}

impl Grid<u8> {
    fn calc_print_time(&self) -> usize {
        let mut total_us = 0;
        for y in 0..self.height as i32 {
            for x in 0..self.width as i32 {
                let base_time = match self.get(&Point { x, y }) {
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
}

fn solve_part1(input: &mut Input) -> usize {
    input.calc_print_time()
}

fn solve_part2(input: &mut Input) -> i32 {
    // We need to form 1 big circuit. I don't know if there's a better way to do this than to kind
    // of brute force/recursive backtrack. We know everything on the board so far is rigid and can't
    // move. So I think we determine valid wires for a point, log which options are valid, pick one,
    // if it makes a loop and it's not the last wire, pick the other, move to the next point. If we
    // have multiple options that don't make a loop, pick one and push the others on a stack. If we
    // ever make a loop before the final piece we backtrack to the previous option on the stack.
    // Continue this until we place all the pieces at which point the final point should be a loop.
    0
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
