use std::collections::HashMap;

use crate::{load_input, point::Point};
use anyhow::Result;
use good_lp::{Constraint, ProblemVariables, Solution, SolverModel, Variable, constraint, scip};

type Input = HashMap<String, Vec<Instruction>>;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Instruction {
    Point(Point),
    Offset(Point, String),
    Range(String, String),
}

pub fn solve() -> Result<()> {
    let input = load_input(2026, 7)?;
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
    println!("Day 7 parsing: {} μs", parse_time.as_micros());
    println!("Day 7 part 1: {} in {} μs", part1, p1.as_micros());
    println!("Day 7 part 2: {} in {} μs", part2, p2.as_micros());
    println!("Day 7 total: {} μs", total.as_micros());
    Ok(())
}

fn parse(input: &str) -> Input {
    // Each instruction can either be a given point, an offset from a point,
    // or halfway between two points. It's technically fully solvable, right?
    // This smells like recursion.
    // AHHH A given location can appear multiple times in the left hand side of the list.
    // Am I going to have to walk backward at some point wtf.
    // Certain points appear multiple times in the LHS and others multiple times
    // in the RHS. Others may only appear once but have no way to locate them.

    let mut map: HashMap<String, Vec<Instruction>> = HashMap::new();

    for line in input.lines() {
        let mut text = line.split_ascii_whitespace();
        let key = text.next().unwrap().to_string();
        // strip "is"
        text.next().unwrap();
        let val = match text.next().unwrap() {
            "at" => {
                let strpoint = text.next().unwrap();
                let (x, y) = strpoint.split_once(",").unwrap();
                Instruction::Point(Point::new(
                    x.parse::<i32>().unwrap(),
                    y.parse::<i32>().unwrap(),
                ))
            }
            "between" => {
                let first = text.next().unwrap();
                // discard "and"
                text.next().unwrap();
                let second = text.next().unwrap();
                Instruction::Range(first.parse().unwrap(), second.parse().unwrap())
            }
            s if s.starts_with("+") | s.starts_with("-") => {
                // let strpoint = text.next().unwrap();
                let (x, y) = s.split_once(",").unwrap();
                let offset = Point::new(x.parse().unwrap(), y.parse().unwrap());
                //discard "from"
                text.next().unwrap();
                let target = text.next().unwrap().to_string();
                Instruction::Offset(offset, target)
            }
            _ => {
                unreachable!("Can't parse this")
            }
        };
        map.entry(key)
            .and_modify(|v| v.push(val.clone()))
            .or_insert(vec![val.clone()]);
    }
    map
}

fn try_recurse(
    loc: &str,
    map: &HashMap<String, Vec<Instruction>>,
    cache: &mut HashMap<String, Point>,
) -> Point {
    // Use the cache to try and make things easier
    if let Some(point) = cache.get(loc) {
        return *point;
    }

    let ins = map.get(loc).unwrap();

    if ins.len() > 1 {
        panic!("I don't know what to do lol");
    }

    let this_point = match &ins[0] {
        Instruction::Point(point) => *point,
        Instruction::Offset(point, next_loc) => *point + try_recurse(next_loc, map, cache),
        Instruction::Range(loc1, loc2) => {
            let p1 = try_recurse(loc1, map, cache);
            let p2 = try_recurse(loc2, map, cache);
            Point::new((p1.x + p2.x) / 2, (p1.y + p2.y) / 2)
        }
    };
    cache.insert(loc.to_string(), this_point);
    this_point
}

fn solve_part1(input: &Input) -> String {
    // The fact that certain locations exist only on the LHS or RHS of the input
    // scares me for part 2. For part 1 let's just assume it's gonna work easy.
    // There's also going to be some sort of memoization speedup I'm going to have
    // to try and find.
    // Might need this, might not?
    let mut cache: HashMap<String, Point> = HashMap::new();

    let coord = try_recurse("SHOVEL", input, &mut cache);

    format!("{}", coord)
}

#[derive(Default)]
struct StringIdxer {
    map: HashMap<String, usize>,
    list: Vec<String>,
}

impl StringIdxer {
    pub fn get_or_insert(&mut self, s: &str) -> usize {
        if let Some(&idx) = self.map.get(s) {
            return idx;
        }

        let curr_idx = self.list.len();
        self.list.push(s.to_owned());
        self.map.insert(s.to_owned(), curr_idx);
        curr_idx
    }
}

fn solve_part2(input: &Input) -> String {
    // Part 2 is "find the X". I assume this now sucks.
    // It does. The only appearance of X is "RHTC is between QNCRK and X".
    // So I need to work backwards. I bet some of this stuff is RHS only, too.
    // Yeah like manually following a few steps back and we've got a RHS only.
    // I will try doing this with a linear solver like I did last year.
    // I will need to convert each string to an index so I can programatically add them into the
    // linear solver and then also recover the value that I need.
    let mut str_map = StringIdxer::default();
    let mut constraints: Vec<Constraint> = Vec::new();
    // Iterate through the instructions, convert the strings to indices, add the constraint (as a
    // f32 not an i32). How do I get this to solve both x and y?
    for (point_name, instrs) in input {
        // Map out all of the variables to indices
        str_map.get_or_insert(point_name);
        for inst in instrs {
            match inst {
                Instruction::Point(_) => {}
                Instruction::Offset(_, nm) => {
                    str_map.get_or_insert(nm);
                }
                Instruction::Range(nm1, nm2) => {
                    str_map.get_or_insert(nm1);
                    str_map.get_or_insert(nm2);
                }
            }
        }
    }
    // Set up our initial problem
    // need 2x variables to account for x and y coords
    let num_vars = str_map.map.len() * 2;
    let mut problem = ProblemVariables::new();
    let vars: Vec<Variable> = (0..num_vars).map(|_| problem.add_variable()).collect();

    // Now add the constraints?
    for (pt_nm, instrs) in input {
        let x_idx = str_map.map.get(pt_nm).unwrap() * 2;
        let y_idx = x_idx + 1;

        for inst in instrs {
            match inst {
                Instruction::Point(point) => {
                    let xcons = constraint!(vars[x_idx] == point.x as f32);
                    let ycons = constraint!(vars[y_idx] == point.y as f32);
                    constraints.push(xcons);
                    constraints.push(ycons);
                }
                Instruction::Offset(point, nm) => {
                    let nx_idx = str_map.map.get(nm).unwrap() * 2;
                    let ny_idx = nx_idx + 1;
                    let xcons = constraint!(vars[x_idx] == vars[nx_idx] + point.x as f32);
                    let ycons = constraint!(vars[y_idx] == vars[ny_idx] + point.y as f32);
                    constraints.push(xcons);
                    constraints.push(ycons);
                }
                Instruction::Range(nm1, nm2) => {
                    let nm1x_idx = str_map.map.get(nm1).unwrap() * 2;
                    let nm1y_idx = nm1x_idx + 1;
                    let nm2x_idx = str_map.map.get(nm2).unwrap() * 2;
                    let nm2y_idx = nm2x_idx + 1;
                    let xcons = constraint!(vars[x_idx] == (vars[nm2x_idx] + vars[nm1x_idx]) / 2);
                    let ycons = constraint!(vars[y_idx] == (vars[nm2y_idx] + vars[nm1y_idx]) / 2);
                    constraints.push(xcons);
                    constraints.push(ycons);
                }
            }
        }
    }
    let mut model = problem.maximise(0.0).using(scip);
    let result = model.with_all(constraints).solve();

    let mut coord = "0,0".to_string();
    match result {
        Ok(res) => {
            let xx_idx = str_map.map.get("X").unwrap() * 2;
            let xy_idx = xx_idx + 1;
            let xxval = res.value(vars[xx_idx]);
            let xyval = res.value(vars[xy_idx]);

            coord = format!("{},{}", xxval, xyval);
            // println!("{}", coord)
        }
        Err(_) => println!("Error with problem"),
    };

    coord
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    const EXAMPLE_2: &str = "A is at 10,20
A is +2,-4 from B
M is at 6,30
M is between B and D
P is between D and Q
P is between E and Q
U is between E and V
U is between W and Y
Z is between Y and K
Z is between V and K
W is +3,+3 from X";

    #[test]
    fn test_part_one() {
        let input = parse(EXAMPLE);
        let ans = "10185,13797".to_string();
        assert_eq!(ans, solve_part1(&input));
    }
    #[test]
    fn test_part_two() {
        let input = parse(EXAMPLE_2);
        let ans = "1,33".to_string();
        assert_eq!(ans, solve_part2(&input));
    }
}
