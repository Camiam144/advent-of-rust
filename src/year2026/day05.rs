use crate::load_input;
use anyhow::Result;
use itertools::Itertools;
use std::{collections::VecDeque, str::FromStr};

type Input = Vec<Op>;

pub fn solve() -> Result<()> {
    let input = load_input(2026, 5)?;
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
    println!("Day 5 parsing: {} μs", parse_time.as_micros());
    println!("Day 5 part 1: {} in {} μs", part1, p1.as_micros());
    println!("Day 5 part 2: {} in {} μs", part2, p2.as_micros());
    println!("Day 5 total: {} μs", total.as_micros());
    Ok(())
}

fn parse(input: &str) -> Input {
    input
        .split_whitespace()
        .map(|s| s.parse::<Op>().unwrap())
        .collect()
}

#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
enum Op {
    Append(usize),
    Mul(usize),
    IntDiv(usize),
    Replace((usize, usize)),
    Oct,
    Bksp,
}

impl FromStr for Op {
    type Err = String;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        if let Some(val) = s.strip_circumfix("[", "]") {
            if val == "oct" {
                return Ok(Op::Oct);
            }
            if val == "bksp" {
                return Ok(Op::Bksp);
            }
            if val.len() == 1 {
                return Ok(Op::Append(
                    val.chars().next().unwrap().to_digit(10).unwrap() as usize,
                ));
            }
            if val.starts_with("/") {
                let div = val.chars().last().unwrap().to_digit(10).unwrap() as usize;
                return Ok(Op::IntDiv(div));
            }
            if val.starts_with("*") {
                let div = val.chars().last().unwrap().to_digit(10).unwrap() as usize;
                return Ok(Op::Mul(div));
            }
            if val.contains(">") {
                let from = val.chars().next().unwrap();
                let to = val.chars().last().unwrap();
                return Ok(Op::Replace((
                    from.to_digit(10).unwrap() as usize,
                    to.to_digit(10).unwrap() as usize,
                )));
            }
        }
        Err(format!("Unrecogized op {}", s))
    }
}

impl Op {
    pub fn do_op(&self, x: usize) -> usize {
        match self {
            Op::Append(v) => x * 10 + v,
            Op::Mul(v) => x * v,
            Op::IntDiv(v) => x / v,
            Op::Replace((f, t)) => swap_digits(x, *f, *t),
            Op::Oct => to_oct_from_dec(x),
            Op::Bksp => x / 10,
        }
    }
}

#[inline]
fn to_oct_from_dec(val: usize) -> usize {
    if val == 0 {
        return 0;
    };
    let mut res = 0;
    let mut mult = 1;
    let mut n = val;

    while n > 0 {
        res += (n % 8) * mult;
        n /= 8;
        mult *= 10;
    }

    res
}

#[inline]
fn swap_digits(val: usize, from: usize, to: usize) -> usize {
    if val == 0 && from == 0 {
        return to;
    }
    let mut res: usize = 0;
    let mut mult = 1;
    let mut n = val;

    while n > 0 {
        let this_digit = n % 10;
        if this_digit == from {
            res += to * mult;
        } else {
            res += this_digit * mult;
        }
        n /= 10;
        mult *= 10;
    }

    res
}

fn solve_part1(input: &Input) -> usize {
    // We can brute force this by generating every 1, 2, and 3 element combination
    // of options, pruning the invalid or no-op ones, holding the results in a
    // set, and then summing the set at the end.
    let mut seen_values: [bool; 1000] = [false; 1000];
    seen_values[0] = true;

    // This might be very slow (it's not bad actually).
    let filtered_ops: Vec<_> = (1..=3)
        .flat_map(|n| std::iter::repeat_n(input, n).multi_cartesian_product())
        .collect();

    for op_combo in filtered_ops.iter() {
        let mut val = 0;
        for op in op_combo {
            val = op.do_op(val);
        }
        seen_values[val] = true;
    }

    // Need to get indices, too.
    seen_values
        .iter()
        .enumerate()
        .fold(0, |acc, (idx, &t)| if t { acc + idx } else { acc })
}

fn solve_part2(input: &Input) -> usize {
    // This part is kind of an inverse of P1. Instead of "given 3 presses, what
    // what numbers can be made?" The question is "given all numbers from 0 to 9999,
    // how many of them can be made with any number of presses?"
    // Idea: Can we BFS over some space of arbitrary size? How do we do this?
    // Do I enqueue vectors of the path I want to explore, and if I hit a value
    // I've already seen I stop because I'm going to cycle? I think I have to enqueue
    // the entire path. (I don't, path doesn't actually matter)

    let mut seen_values: [bool; 10000] = [false; 10000];
    seen_values[0] = true;

    let mut queue: VecDeque<(&Op, usize)> = VecDeque::with_capacity(10000);

    for op in input {
        queue.push_back((op, 0));
    }

    while let Some((op, val)) = queue.pop_front() {
        let newval = op.do_op(val);

        // This is true if the val is new
        if newval <= 9999 && !seen_values[newval] {
            seen_values[newval] = true;
            for op in input {
                queue.push_back((op, newval));
            }
        }
    }

    seen_values
        .iter()
        .enumerate()
        .fold(0, |acc, (idx, &t)| if t { acc + idx } else { acc })
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_oct() {
        let tests = [[0, 0], [8, 10], [10, 12], [64, 100]];

        for [input, answer] in tests {
            assert!(answer == to_oct_from_dec(input));
        }
    }

    #[test]
    fn test_swap_digits() {
        let tests = [
            [1234, 2, 3, 1334],
            [9999, 9, 8, 8888],
            [1111, 2, 3, 1111],
            [5, 5, 7, 7],
            [0, 0, 5, 5],
        ];
        for [input, from, to, ans] in tests {
            assert!(ans == swap_digits(input, from, to));
        }
    }

    #[test]
    fn test_part_one() {
        let input = parse(EXAMPLE);
        let ans = 4268;
        assert_eq!(ans, solve_part1(&input));
    }
    #[test]
    fn test_part_two() {
        let input = parse(EXAMPLE);
        let ans = 35332647;
        assert_eq!(ans, solve_part2(&input));
    }
}
