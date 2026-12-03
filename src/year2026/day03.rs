use crate::{Grid, Point, load_input};
use anyhow::Result;

type Input = Grid<u8>;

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
    Grid::new_from_str(input)
}

fn solve_part1(input: &Input) -> i32 {
    let mut num_squares = 0;
    let all_points: Vec<Point> = input.find_all(&b'#').collect();

    // Want to go through the points (start top left), find any in same row (top right corner),
    // then look in same col (bottom left corner), then check bottom right.
    // Break out on any failure, continue until no more points exist in same row,
    // then move on.
    for (idx, point) in all_points.iter().enumerate() {
        for point2 in all_points[idx + 1..].iter() {
            if point2.y == point.y && point.x < point2.x {
                let dist = point.manhattan(point2);

                let bottom_left = Point {
                    x: point.x,
                    y: point.y + dist,
                };

                let bottom_right = Point {
                    x: point.x + dist,
                    y: bottom_left.y,
                };

                if input.contains(&bottom_left)
                    && input.get(&bottom_left).is_some_and(|v| v == &b'#')
                    && input.contains(&bottom_right)
                    && input.get(&bottom_right).is_some_and(|v| v == &b'#')
                {
                    num_squares += 1;
                }
            }
        }
    }

    num_squares
}

fn solve_part2(input: &Input) -> i32 {
    // TODO: implementation
    0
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
        let input = parse(EXAMPLE);
        let ans = 1;
        assert_eq!(ans, solve_part2(&input));
    }
}

