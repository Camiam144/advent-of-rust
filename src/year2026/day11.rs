use std::ops::Range;

use crate::load_input;
use anyhow::Result;

type Input = Vec<(Operation, Option<Condition>)>;

pub fn solve() -> Result<()> {
    let input = load_input(2026, 11)?;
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
    println!("Day 11 parsing: {} μs", parse_time.as_micros());
    println!("Day 11 part 1: {} in {} μs", part1, p1.as_micros());
    println!("Day 11 part 2: {} in {} μs", part2, p2.as_micros());
    println!("Day 11 total: {} μs", total.as_micros());
    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
enum Operation {
    Add(isize),
    SubFrom(isize),
}

#[derive(Debug, PartialEq, Eq)]
enum Condition {
    LessThan(isize),
    GreaterThan(isize),
}

fn parse(input: &str) -> Input {
    let mut instr = Vec::new();

    for l in input.lines() {
        let mut this_instr: (Operation, Option<Condition>) = (Operation::Add(0), None);
        let expr = l.split_once("=").expect("No = on line").1.trim();
        let mut split_expr = expr.split_whitespace();
        if let Ok(num) = split_expr.next().unwrap().parse::<isize>() {
            this_instr.0 = Operation::SubFrom(num);
            split_expr.next().unwrap();
            split_expr.next().unwrap();
        } else {
            split_expr.next().unwrap();
            let num = split_expr.next().unwrap().parse::<isize>().unwrap();
            this_instr.0 = Operation::Add(num);
        }

        if split_expr.next().is_some_and(|e| e == "if") {
            split_expr.next().unwrap();
            match split_expr.next().unwrap() {
                "<" => {
                    let num = split_expr.next().unwrap().parse::<isize>().unwrap();
                    this_instr.1 = Some(Condition::LessThan(num));
                }
                ">" => {
                    let num = split_expr.next().unwrap().parse::<isize>().unwrap();
                    this_instr.1 = Some(Condition::GreaterThan(num));
                }
                _ => {
                    unreachable!()
                }
            }
        }

        instr.push(this_instr);
    }

    instr
}

fn solve_part1(input: &Input) -> isize {
    let mut acc = 2026;

    for (op, cond) in input {
        match (op, cond) {
            (Operation::SubFrom(val), Some(Condition::LessThan(cnd_val))) => {
                if acc < *cnd_val {
                    acc = val - acc;
                }
            }
            (Operation::SubFrom(val), Some(Condition::GreaterThan(cnd_val))) => {
                if acc > *cnd_val {
                    acc = val - acc;
                }
            }
            (Operation::Add(val), Some(Condition::LessThan(cnd_val))) => {
                if acc < *cnd_val {
                    acc += val;
                }
            }
            (Operation::Add(val), Some(Condition::GreaterThan(cnd_val))) => {
                if acc > *cnd_val {
                    acc += val;
                }
            }
            (Operation::Add(val), None) => acc += val,
            (Operation::SubFrom(val), None) => acc = val - acc,
        }
    }

    acc
}

fn solve_part2(input: &Input) -> usize {
    #[allow(clippy::single_range_in_vec_init)]
    let mut intervals: Vec<Range<isize>> = vec![2026..2027];
    let mut buffer: Vec<Range<isize>> = Vec::new();
    // I need to run through the instruction list backwards and inverted, carefully splitting and
    // merging intervals at each instruction. I also think I need to run through *all* of my
    // intervals, at least until I can prune (eg condition is x <= val and x[0] is > val)
    // Disclaimer: Definitely used Claude to help with the logic of the problem, I knew I had to
    // work backwards through inverted instructions, and based on reddit advent of code hints I knew
    // I had to use ranges to make the problem tractable, but that was about as far as I could get
    // on my own. All code is written & debugged by me, Claude only helped with the concepts.

    for (op, cond) in input.iter().rev() {
        for Range { start, end } in intervals.iter() {
            // If we're always going to do the transformation first just do them
            let new = match op {
                Operation::Add(val) => {
                    let s = start.saturating_sub(*val);
                    let e = end.saturating_sub(*val);
                    s..e
                }
                Operation::SubFrom(val) => {
                    let e = val.saturating_sub(start.saturating_sub(1));
                    let s = val.saturating_sub(end.saturating_sub(1));
                    s..e
                }
            };
            match cond {
                // I need to look at 2 branches, the range before I apply the transform and the
                // range after I apply the transform.
                Some(Condition::LessThan(condval)) => {
                    // Transformed needs to be >= value, old needs to be < value
                    let new_interval = new.start..new.end.min(*condval);
                    let old_interval = *start.max(condval)..*end;
                    if !new_interval.is_empty() {
                        buffer.push(new_interval);
                    }
                    if !old_interval.is_empty() {
                        buffer.push(old_interval);
                    }
                }
                Some(Condition::GreaterThan(condval)) => {
                    // Transformed needs to be <= value, old needs to be > value
                    let new_interval = new.start.max(*condval + 1)..new.end;
                    let old_interval = *start..*end.min(&(condval + 1));
                    if !new_interval.is_empty() {
                        buffer.push(new_interval);
                    }
                    if !old_interval.is_empty() {
                        buffer.push(old_interval);
                    }
                }
                None => buffer.push(new),
            }
        }
        // Sort and merge here?
        buffer.sort_unstable_by_key(|r| r.start);
        // Rust has dedup and dedup by key which might be useful.
        buffer.dedup_by(|a, b| {
            // Since these come in 'backwards'
            if a.start <= b.end {
                // set this range's end point to the larger of the two
                b.end = b.end.max(a.end);
                true
            } else {
                false
            }
        });
        (intervals, buffer) = (buffer, intervals);
        buffer.clear();
    }

    intervals
        .into_iter()
        .fold(0, |acc, r| acc + (r.end - r.start)) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn test_part_one() {
        let input = parse(EXAMPLE);
        let ans = 3545;
        assert_eq!(ans, solve_part1(&input));
    }
    #[test]
    fn test_part_two() {
        let input = parse(EXAMPLE);
        let ans = 40;
        assert_eq!(ans, solve_part2(&input));
    }
}
