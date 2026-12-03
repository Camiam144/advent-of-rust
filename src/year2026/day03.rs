use crate::{Grid, Point, load_input};
use anyhow::Result;

type Input = (i32, i32);

pub fn solve() -> Result<()> {
    let input = load_input(2026, 3)?;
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
    println!("Day 3 parsing: {} μs", parse_time.as_micros());
    println!("Day 3 part 1: {} in {} μs", part1, p1.as_micros());
    println!("Day 3 part 2: {} in {} μs", part2, p2.as_micros());
    println!("Day 3 total: {} μs", total.as_micros());
    Ok(())
}

fn parse(input: &str) -> Input {
    let grid = Grid::new_from_str(input);
    let mut num_squares = (0, 0);
    let all_points: Vec<Point> = grid.find_all(&b'#').collect();

    // Need to go through every point and check all points to the right and/or down.
    // And then check if the manhattan distance at each appropriate angle is there.
    // honestly this should be combined with part 1 because this solution is a superset
    // of part 1.
    for (idx, point) in all_points.iter().enumerate() {
        for point2 in all_points[idx + 1..].iter() {
            // Only look at rotated "top-right" possibilities.
            if point.x < point2.x {
                let d_x = (point2.x - point.x).abs();
                let d_y = (point2.y - point.y).abs();

                let bottom_left = Point {
                    x: point.x - d_y,
                    y: point.y + d_x,
                };

                let bottom_right = Point {
                    x: bottom_left.x + d_x,
                    y: bottom_left.y + d_y,
                };

                if grid.contains(&bottom_left)
                    && grid.get(&bottom_left).is_some_and(|v| v == &b'#')
                    && grid.contains(&bottom_right)
                    && grid.get(&bottom_right).is_some_and(|v| v == &b'#')
                {
                    num_squares.1 += 1;
                    if point.y == point2.y {
                        num_squares.0 += 1;
                    }
                }
            }
        }
    }
    num_squares
}

fn solve_part1(input: &Input) -> i32 {
    input.0
}

fn solve_part2(input: &Input) -> i32 {
    input.1
}

#[cfg(test)]
mod tests {
    use super::*;

    // 1
    const EXAMPLE: &str = "#...#
.....
.....
.....
#...#";

    // 2
    const EXAMPLE_2: &str = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

    // 5
    const EXAMPLE_3: &str = "#.#.#
.....
#.#.#
.....
#.#.#";

    // 30
    const EXAMPLE_4: &str = "#####
#####
#####
#####
#####";

    // 1
    const P2_EXAMPLE: &str = ".#...
....#
.....
#....
...#.";

    // 6
    const P2_EXAMPLE_2: &str = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

    // 5
    const P2_EXAMPLE_3: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

    // 196
    const P2_EXAMPLE_4: &str = "#######
#######
#######
#######
#######
#######
#######";

    #[test]
    fn test_part_one() {
        let tests = [
            (EXAMPLE, 1),
            (EXAMPLE_2, 2),
            (EXAMPLE_3, 5),
            (EXAMPLE_4, 30),
        ];
        for (example, ans) in tests.iter() {
            let input = parse(example);
            assert_eq!(*ans, solve_part1(&input));
        }
    }
    #[test]
    fn test_part_two() {
        let tests = [
            (P2_EXAMPLE, 1),
            (P2_EXAMPLE_2, 6),
            (P2_EXAMPLE_3, 5),
            (P2_EXAMPLE_4, 196),
        ];
        for (example, ans) in tests.iter() {
            let input = parse(example);
            assert_eq!(*ans, solve_part2(&input));
        }
    }
}

