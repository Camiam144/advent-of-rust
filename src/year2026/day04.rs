use crate::load_input;
use anyhow::Result;

pub fn solve() -> Result<()> {
    let input = load_input(2026, 4)?;
    let start_parse = std::time::Instant::now();
    let parsed_input = parse(&input);
    let parse_time = start_parse.elapsed();
    let start = std::time::Instant::now();
    let part1 = solve_part1(parsed_input);
    let p1 = start.elapsed();
    let start2 = std::time::Instant::now();
    let part2 = solve_part2(parsed_input);
    let p2 = start2.elapsed();
    let total = start_parse.elapsed();
    println!("Day 4 parsing: {} μs", parse_time.as_micros());
    println!("Day 4 part 1: {} in {} μs", part1, p1.as_micros());
    println!("Day 4 part 2: {} in {} μs", part2, p2.as_micros());
    println!("Day 4 total: {} μs", total.as_micros());
    Ok(())
}

fn parse(input: &str) -> &str {
    input
}

fn min_instructions(barcode: &[u8], buffer: &mut Vec<u8>) -> usize {
    let max_len = barcode.len();

    'bigloop: for l in 1..=barcode.len() {
        let mut chunks = barcode.chunks(l);
        buffer.clear();
        buffer.extend_from_slice(chunks.next().unwrap());

        for chunk in chunks {
            for (w, &c) in buffer.iter_mut().zip(chunk) {
                if c == b'?' {
                    // input can be anything
                    continue;
                } else if *w == b'?' {
                    // Replace potential instruction with current value
                    *w = c;
                } else if *w != c {
                    // collision
                    continue 'bigloop;
                }
            }
        }
        return l;
    }
    max_len
}

fn solve_part1(input: &str) -> usize {
    let mut buffer = Vec::with_capacity(8);
    input
        .trim()
        .split("\n")
        .map(|l| min_instructions(l.as_bytes(), &mut buffer))
        .sum()
}

fn solve_part2(input: &str) -> i32 {
    // All one big instruction now. Can I use the same approach but one pass and
    // with a vector?
    let big_barcode = input.trim().replace("\n", "").as_bytes().to_vec();
    let mut buffer = Vec::with_capacity(big_barcode.len());

    min_instructions(&big_barcode, &mut buffer) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    const EXAMPLE_2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn test_part_one() {
        let input = parse(EXAMPLE);
        let ans = 16;
        assert_eq!(ans, solve_part1(&input));
    }
    #[test]
    fn test_part_two() {
        let input = parse(EXAMPLE_2);
        let ans = 16;
        assert_eq!(ans, solve_part2(&input));
    }
}
