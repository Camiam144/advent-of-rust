use std::collections::{HashMap, HashSet};

use crate::{grid::Grid, load_input, point::Point};
use anyhow::Result;

type Input = Grid<usize>;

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

fn map_grid(input: &HashMap<usize, Vec<usize>>) -> Grid<usize> {
    // I couldn't figure out how to do this with math. I think the answer is to
    // reconstruct the entire grid, transform it onto the given coordinates, and then
    // simply read the answer.
    // We start at any corner, call that Point(0,0), and then move in one direction
    // until we hit the next corner, then we can just go row-by-row until we're done.
    let size = input.keys().len().isqrt();
    let mut mapped_grid = Grid::new(size, size, 0);
    let mut placed = HashSet::new();

    // Find a corner, any corner
    let corners: Vec<usize> = input
        .iter()
        .filter_map(|(k, v)| if v.len() == 2 { Some(*k) } else { None })
        .collect();

    let mut light = corners[0];
    *mapped_grid.get_mut(&Point { x: 0, y: 0 }).unwrap() = light;
    placed.insert(light);

    // Lay out the first row
    // Have to find the linked values that aren't middle pieces
    for x in 1..size {
        let next_light = input
            .get(&light)
            .unwrap()
            .iter()
            .find(|&l| !placed.contains(l) && input.get(l).unwrap().len() <= 3)
            .unwrap();
        light = *next_light;
        *mapped_grid.get_mut(&Point { x: x as i32, y: 0 }).unwrap() = light;
        placed.insert(light);
    }

    // Finish the rest of the grid
    for y in 1..size {
        for x in 0..size {
            let prev_row_light = mapped_grid
                .get(&Point {
                    x: x as i32,
                    y: y as i32 - 1,
                })
                .unwrap();
            // If we go left to right one row at a time we will always have exactly one light we
            // haven't seen
            let light = input
                .get(prev_row_light)
                .unwrap()
                .iter()
                .find(|&l| !placed.contains(l))
                .unwrap();
            *mapped_grid
                .get_mut(&Point {
                    x: x as i32,
                    y: y as i32,
                })
                .unwrap() = *light;
            placed.insert(*light);
        }
    }

    // println!("{:?}", mapped_grid);
    mapped_grid
}

fn parse(input: &str) -> Input {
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

    map_grid(&map)
}

fn solve_part1(input: &Input) -> usize {
    // Find the center of the grid
    let x = input.width / 2;
    let y = input.height / 2;

    *input
        .get(&Point {
            x: x as i32,
            y: y as i32,
        })
        .unwrap()
}

// Use these points to represent vectors
fn cross_product(v1: &Point, v2: &Point) -> i32 {
    v1.x * v2.y - v1.y * v2.x
}

fn solve_part2(input: &Input) -> String {
    // In this problem I'm given 3 coordinates for lights 1, 2, and 3 and need
    // to find the coordinate of light 2026. Given these three coordinates and their lights,
    // I need to determine the transformation to map my old grid onto these three points.

    let [d, e, f] = [Point::new(47, 30), Point::new(29, 59), Point::new(56, 35)];
    let [a, b, c, target] = [
        input.find(&1).unwrap(),
        input.find(&2).unwrap(),
        input.find(&3).unwrap(),
        input.find(&2026).unwrap(),
    ];

    // println!("a {:?}, b {:?}, c {:?}, target {:?}", a, b, c, target);
    // println!("a' {:?}, b' {:?}, c' {:?}", d, e, f);

    // Arbitrarily define light 1 as the origin of both coordinates.
    // We have 2 basis vectors: 1-2 and 1-3 that we can map between the coordinates,
    // and then we can calculate the 1-2026 vector transformation.
    let [db, dc, dtarget] = [b, c, target].map(|point| point - a);
    // println!("db {:?}, dc {:?}, dtarget {:?}", db, dc, dtarget);
    // New basis vectors i, j. Need to map t, u, onto i, j.
    let [de, df] = [e, f].map(|point| point - d);
    // println!("de {:?}, df {:?}", de, df);

    // Do Cramer's Rule I guess? I so forget all my geometry. Thanks Gemini for the explanation I
    // guess.
    let det = cross_product(&db, &dc);
    let sx_num = de * dc.y - df * db.y;
    let sx = Point {
        x: sx_num.x / det,
        y: sx_num.y / det,
    };
    let sy_num = de * (-dc.x) + df * db.x;
    let sy = Point {
        x: sy_num.x / det,
        y: sy_num.y / det,
    };
    // println!("sx_num {:?}, sy_num {:?}", sx_num, sy_num);
    // println!("det {}, sx {:?}, sy {:?}", det, sx, sy);

    // Then allegedly
    let mapped_target = d + sx * dtarget.x + sy * dtarget.y;

    format!("{},{}", mapped_target.x, mapped_target.y)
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
        let ans = "12,22".to_string();
        assert_eq!(ans, solve_part2(&input));
    }
}
