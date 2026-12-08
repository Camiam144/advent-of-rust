use std::collections::VecDeque;

use crate::load_input;
use anyhow::Result;

struct Input {
    pub seed: String,
    pub p1start: usize,
    pub length: usize,
    pub p2start: usize,
}

pub fn solve() -> Result<()> {
    let input = load_input(2026, 8)?;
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
    println!("Day 8 parsing: {} μs", parse_time.as_micros());
    println!("Day 8 part 1: {} in {} μs", part1, p1.as_micros());
    println!("Day 8 part 2: {} in {} μs", part2, p2.as_micros());
    println!("Day 8 total: {} μs", total.as_micros());
    Ok(())
}

fn parse(input: &str) -> Input {
    let mut l = input.lines();
    let seed = l
        .next()
        .map(|e| e.split_once(":").unwrap().1.trim())
        .unwrap()
        .to_string();
    let start = l
        .next()
        .map(|s| s.split_once(":").unwrap().1.trim())
        .unwrap()
        .parse()
        .unwrap();
    let length = l
        .next()
        .map(|s| s.split_once(":").unwrap().1.trim())
        .unwrap()
        .parse()
        .unwrap();

    Input {
        seed,
        p1start: start,
        length,
        p2start: start + 100000000000000,
    }
}

#[inline]
fn positive_quadratic(a: isize, b: isize, c: isize) -> usize {
    (((b.pow(2) - 4 * a * c).isqrt() - b) / (2 * a)) as usize
}

fn solve_part1(input: &Input) -> String {
    // I think today is one of those puzzles where part 1 is like "ooh the brute force solution is
    // so enticing" and the part 2 is "haha you did the brute force solution like a sucker."
    // I'm going to try to do the not-brute force solution.
    // Go through char-by-char while tracking what step we're on and how many chars
    // to move and then keep pushing them into the buffer? Once we have enough chars, we stop
    // pushing more and just calculate the index we want to start at?
    // The string must be at least start + length chars long.
    // Calculate the second to last step so we can stop on time
    // n (n + 1) / 2 <= start + length
    // n^2 + n - 2 * (start + length) >= 0
    let last_step: usize = positive_quadratic(
        1,
        1,
        -2 * (input.p1start + input.seed.chars().count()) as isize,
    ) + 1;

    // I think I also need to calculate when I'm done and have a sufficiently long string
    // I know for my input I need to take like 55 steps to have enough chars, but at some point I
    // can stop tracking because I have enough chars in my initial string.

    let mut idx = input.seed.chars().count();
    let buff_size = idx + 2 * (last_step - 1);
    let mut buffer: Vec<char> = Vec::with_capacity(buff_size);

    for c in input.seed.chars() {
        buffer.push(c);
    }
    let mut rev_buffer = Vec::with_capacity(last_step);
    // Buffer is now filled with the seed.
    // For each step, we need to copy step_num elements, reverse them,
    // and add them back on the string.
    for n in 1..=last_step {
        // println!("Step {n}");
        if buffer.len() <= buff_size {
            rev_buffer.clear();
            // Extract the next n elements into a temp buffer for reversing
            for i in (n - 1)..(2 * n - 1) {
                let c = buffer.get(i).unwrap();
                rev_buffer.push(*c);
            }
            rev_buffer.reverse();
            // Push the reversed letters into the buffer
            for &c in rev_buffer.iter() {
                buffer.push(c);
            }
        }
        idx += n;
    }

    println!(
        "P1 buffer size: {} mb",
        (buffer.len() * std::mem::size_of::<char>()) as f64 / 1_000_000.0
    );

    // We need to calculate the starting index in our slice. We now know the string we have is
    // sufficiently long to contain the answer. We can map the "starting" index back to the original
    // I know last_step + length maps to idx. The idx at last_step - 1 maps to idx - last_step
    // So the bounds on the last chunk I moved are length + [idx - last_step, idx] which map back to
    // the chunk at [last_step, 2*last_step - 1];
    // Indices that cross a chunk boundary can't be mapped continuously?
    // In the example, we need indices 60-68 (1 indexed), 60-61 crosses a chunk boundary.
    // Let's assume we know the password will cover no more than the final 2 chunks.
    // We need 2 slices, one from the final slice and one from the second to final slice

    let end_idx = input.p1start + input.length;
    let mapped_end = last_step + (idx - end_idx);
    let mapped_chunk_boundary = 2 * last_step - 1;
    let last_chunk_slice_end = if mapped_end + input.length <= mapped_chunk_boundary {
        mapped_end + input.length
    } else {
        mapped_chunk_boundary
    };

    let last_slice: String = buffer[mapped_end..last_chunk_slice_end]
        .iter()
        .rev()
        .collect();

    // To get the remaining letters, we have to count *up* from the previous slice
    let rem_letters = input.length - (last_chunk_slice_end - mapped_end);
    let prev_slice_start = last_step - 1 - 1;
    let prev_slice_end = prev_slice_start + rem_letters;
    // println!("start {}, end {}", prev_slice_start, prev_slice_end);
    let first_slice: String = buffer[prev_slice_start..prev_slice_end]
        .iter()
        .rev()
        .collect();

    format!("{}{}", first_slice, last_slice)
}

fn solve_part2(input: &Input) -> String {
    // HAHA I was right:
    // You need to add 100000000000000 to the "Password start" value.
    // Let's see if it's still good enough...
    // Need to refactor some crap out.

    let last_step: usize = positive_quadratic(
        1,
        1,
        -2 * (input.p2start + input.seed.chars().count()) as isize,
    ) + 1;

    // I think I also need to calculate when I'm done and have a sufficiently long string
    // I know for my input I need to take like 55 steps to have enough chars, but at some point I
    // can stop tracking because I have enough chars in my initial string.

    let mut idx = input.seed.chars().count();
    let buff_size = idx + 2 * (last_step - 1);
    let mut buffer: Vec<char> = Vec::with_capacity(buff_size);

    for c in input.seed.chars() {
        buffer.push(c);
    }
    let mut rev_buffer = Vec::with_capacity(last_step);
    // Buffer is now filled with the seed.
    // For each step, we need to copy step_num elements, reverse them,
    // and add them back on the string.
    for n in 1..=last_step {
        // println!("Step {n}");
        if buffer.len() <= buff_size {
            rev_buffer.clear();
            // Extract the next n elements into a temp buffer for reversing
            for i in (n - 1)..(2 * n - 1) {
                let c = buffer.get(i).unwrap();
                rev_buffer.push(*c);
            }
            rev_buffer.reverse();
            // Push the reversed letters into the buffer
            for &c in rev_buffer.iter() {
                buffer.push(c);
            }
        }
        idx += n;
    }

    println!(
        "P2 buffer size: {} mb",
        (buffer.len() * std::mem::size_of::<char>()) as f64 / 1_000_000.0
    );
    // We need to calculate the starting index in our slice. We now know the string we have is
    // sufficiently long to contain the answer. We can map the "starting" index back to the original
    // I know last_step + length maps to idx. The idx at last_step - 1 maps to idx - last_step
    // So the bounds on the last chunk I moved are length + [idx - last_step, idx] which map back to
    // the chunk at [last_step, 2*last_step - 1];
    // Indices that cross a chunk boundary can't be mapped continuously?
    // In the example, we need indices 60-68 (1 indexed), 60-61 crosses a chunk boundary.
    // Let's assume we know the password will cover no more than the final 2 chunks.
    // We need 2 slices, one from the final slice and one from the second to final slice

    let end_idx = input.p2start + input.length;
    let mapped_end = last_step + (idx - end_idx);
    let mapped_chunk_boundary = 2 * last_step - 1;
    let last_chunk_slice_end = if mapped_end + input.length <= mapped_chunk_boundary {
        mapped_end + input.length
    } else {
        mapped_chunk_boundary
    };

    let last_slice: String = buffer[mapped_end..last_chunk_slice_end]
        .iter()
        .rev()
        .collect();

    // To get the remaining letters, we have to count *up* from the previous slice
    let rem_letters = input.length - (last_chunk_slice_end - mapped_end);
    let prev_slice_start = last_step - 1 - 1;
    let prev_slice_end = prev_slice_start + rem_letters;
    // println!("start {}, end {}", prev_slice_start, prev_slice_end);
    let first_slice: String = buffer[prev_slice_start..prev_slice_end]
        .iter()
        .rev()
        .collect();

    format!("{}{}", first_slice, last_slice)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn test_part_one() {
        let input = parse(EXAMPLE);
        let ans = "dceacbed";
        assert_eq!(ans, solve_part1(&input));
    }
    #[test]
    fn test_part_two() {
        let input = parse(EXAMPLE);
        let ans = "edebcaac".to_string();
        assert_eq!(ans, solve_part2(&input));
    }
}

