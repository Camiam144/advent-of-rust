use crate::load_input;
use anyhow::Result;

type Input = Vec<Vec<u8>>;

pub fn solve() -> Result<()> {
    let input = load_input(2026, 4)?;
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
    println!("Day 4 parsing: {} μs", parse_time.as_micros());
    println!("Day 4 part 1: {} in {} μs", part1, p1.as_micros());
    println!("Day 4 part 2: {} in {} μs", part2, p2.as_micros());
    println!("Day 4 total: {} μs", total.as_micros());
    Ok(())
}

fn parse(input: &str) -> Input {
    input
        .trim()
        .lines()
        .map(|l| l.as_bytes().to_vec())
        .collect()
}

fn calc_min_instructions(barcode: &[u8]) -> usize {
    todo!()
}

fn solve_part1(input: &Input) -> i32 {
    // So I think we're looking for the smallest repeating substring within
    // the input. All strings are 2-8 chars long (inclusive). Question marks
    // can be replaced with anything. You won't ever want a letter that isn't already present.
    // I don't think the specific letters actually matter.
    //
    // If there are 0 or 1 letters, you need 1 instruction regardless of order.
    // If there are 2 distinct letters in 3 spots, you need either 2 or 3 instructions?
    // rv? = 2, ?rv = 2, r?v = 3
    // ?rv? = 2, r?v?r = 3 r?v?r?v? = 4
    // Is there some pattern with even and odd and location of numbers?
    // Is it something with like "sliding" a window across until you have the minimum
    // sized window that works?
    let mut total_instructions = 0;
    // let mut window = Vec::with_capacity(8);
    let mut window = [b'?'; 8];

    for barcode in input.iter() {
        // I don't know the best way to do this so I will start here. Define a
        // window of length L. Slide it forward by L, see if there is a collision.
        // If no collision, fill any "?" with the any letters and slide forward again.
        // If at any point we have a collision, go back to the beginning and extend
        // the window length by 1 and repeat. Window length = instructions.
        let mut valid = false;
        let mut window_len = 1;
        // println!("Barcode: {:?}", barcode);
        'bigloop: while !valid && window_len < barcode.len() {
            window.fill(b'?');
            // window.extend_from_slice(&barcode[..window_len]);
            // println!("Trying window len {}", window_len);

            for chunk in barcode.chunks(window_len) {
                // println!("Chunk {:?}", chunk);
                for (i, elem) in chunk.iter().enumerate() {
                    // println!("elem: {}, window_ elem {}", elem, window[i]);
                    if elem == &window[i] {
                        // if barcode element and window match, we're good,
                        // can be both matching letters or both "?".
                        // println!("match")
                    } else if elem != &b'?' && window[i] == b'?' {
                        // if barcode element is a letter and window element is a '?'
                        // then populate the window with the barcode element
                        // println!("set window val at index {} to {}", i, elem);
                        window[i] = *elem;
                    } else if elem != &b'?' && window[i] != b'?' && elem != &window[i] {
                        // Neither element is a ? and they aren't the same, we have
                        // a collision and this window is invalid.
                        // println!("collision, increasing window size");
                        window_len += 1;
                        continue 'bigloop;
                    }
                }
            }
            // We finished all chunks without breaking
            // println!("all good with window size {}", window_len);
            valid = true;
        }
        total_instructions += window_len;
    }

    total_instructions as i32
}

fn solve_part2(input: &Input) -> i32 {
    // All one big instruction now. Can I use the same approach but one pass and
    // with a vector?
    let big_barcode: Vec<u8> = input.iter().flatten().copied().collect();
    let mut window = vec![b'?'; big_barcode.len()];
    let mut valid = false;
    let mut window_len = 1;
    // println!("Barcode: {:?}", barcode);
    'bigloop: while !valid && window_len < big_barcode.len() {
        window.fill(b'?');
        // println!("Trying window len {}", window_len);

        for chunk in big_barcode.chunks(window_len) {
            // println!("Chunk {:?}", chunk);
            for (i, elem) in chunk.iter().enumerate() {
                // println!("elem: {}, window_ elem {}", elem, window[i]);
                if elem == &window[i] {
                    // if barcode element and window match, we're good,
                    // can be both matching letters or both "?".
                    // println!("match")
                } else if elem != &b'?' && window[i] == b'?' {
                    // if barcode element is a letter and window element is a '?'
                    // then populate the window with the barcode element
                    // println!("set window val at index {} to {}", i, elem);
                    window[i] = *elem;
                } else if elem != &b'?' && window[i] != b'?' && elem != &window[i] {
                    // Neither element is a ? and they aren't the same, we have
                    // a collision and this window is invalid.
                    // println!("collision, increasing window size");
                    window_len += 1;
                    continue 'bigloop;
                }
            }
        }
        // We finished all chunks without breaking
        // println!("all good with window size {}", window_len);
        valid = true;
    }

    window_len as i32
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

