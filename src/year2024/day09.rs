use crate::load_input;
use anyhow::Result;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub fn solve() -> Result<()> {
    let input = load_input(2024, 9)?;
    let start = std::time::Instant::now();
    let part1 = solve_part1(&input);
    let p1 = std::time::Instant::now();
    println!("Day 9 part 1: {} in {} μs", part1, (p1 - start).as_micros());
    let start2 = std::time::Instant::now();
    let part2 = solve_part2(&input);
    let p2 = std::time::Instant::now();
    println!(
        "Day 9 part 2: {} in {} μs",
        part2,
        (p2 - start2).as_micros()
    );
    Ok(())
}

fn solve_part1(input: &str) -> usize {
    // Convert the input string to a vec of ints for easier indexing
    let disk: Vec<usize> = input
        .trim()
        .chars()
        .map(|c| c.to_digit(10).expect("couldn't unwrap digit") as usize)
        .collect();
    let mut checksum = 0;
    let mut idx = 0;
    let mut left = 0;
    let mut right = disk.len() - 1;
    let mut available = disk[right];
    // let mut block_val = 0;
    // block_val is always going to be either left / 2 or right / 2

    'outer: while left < right {
        let num_blocks = disk[left];
        let mut free_spaces = disk[left + 1];
        // Add the block to the checksum
        for _ in 0..num_blocks {
            checksum += (left / 2) * idx;
            idx += 1;
        }
        left += 2;

        // Fill free spaces from higher values
        while free_spaces > 0 {
            checksum += (right / 2) * idx;
            idx += 1;
            free_spaces -= 1;
            available -= 1;
            if available == 0 {
                right -= 2;
                if right < left {
                    break 'outer;
                }
                available = disk[right];
            }
        }
    }
    // Clean up any available that are still left
    for _ in 0..available {
        checksum += idx * (right / 2);
        idx += 1;
    }

    checksum
}

fn solve_part2(input: &str) -> usize {
    // The approach on this problem was ruined for me when I was looking up why
    // my part 1 wasn't working
    // Basically we can use 9 different min-heaps to store the index of
    // "holes" of size 1-9, and then use 2 pointers to iterate backwards from
    // the end filling the first available hole and forwards from the beginning
    // to the next hole.
    let disk: Vec<usize> = input
        .trim()
        .chars()
        .map(|c| c.to_digit(10).expect("couldn't unwrap digit") as usize)
        .collect();
    let mut checksum = 0;
    let mut idx = 0;
    // For efficiency, I think we want to walk front to back while filling
    // the min heaps, then run back to front while calculating the checksum?
    // The part to keep track of is if we don't fully fill a hole, we have to
    // put the new hole into the appropriate heap.
    // If we have 10 heaps and just ignore the first one the indexing is trivial
    let mut holes: [BinaryHeap<_>; 10] = [
        BinaryHeap::new(),
        BinaryHeap::new(),
        BinaryHeap::new(),
        BinaryHeap::new(),
        BinaryHeap::new(),
        BinaryHeap::new(),
        BinaryHeap::new(),
        BinaryHeap::new(),
        BinaryHeap::new(),
        BinaryHeap::new(),
    ];

    // run front to back and build heaps:
    for i in (0..disk.len()).step_by(2) {
        let block_len = disk[i];
        let space = if i == disk.len() - 1 { 0 } else { disk[i + 1] };
        // update idx
        idx += block_len;
        // Push idx into the proper sized heap
        if space > 0 {
            holes.get_mut(space).unwrap().push(Reverse(idx));
        }
        // Update idx again
        idx += space;
    }
    // println!("{:?}", holes);

    // Next we run back to front and try to move the blocks.
    let mut block_val = (disk.len() - 1) / 2;

    for i in (0..=(disk.len() - 1)).rev().step_by(2) {
        let block_len = disk[i];
        let space = if i == disk.len() - 1 { 0 } else { disk[i + 1] };
        idx -= block_len;
        idx -= space;
        let mut min_idx = idx;
        let mut hole_size = 0;
        // Run through each heap of an equal or larger size and find the first available spot
        for (h, heap) in holes.iter_mut().enumerate().skip(block_len) {
            if let Some(Reverse(hole_idx)) = heap.peek()
                && *hole_idx < min_idx
            {
                hole_size = h;
                min_idx = *hole_idx;
            }
        }

        // If we found a spot, move the block, update the hole size, and calc the checksum
        let mut start_calc_idx = idx;
        if min_idx != idx {
            // Get the hole
            let Reverse(hole_idx) = holes[hole_size].pop().unwrap();
            let remaining_space = hole_size - block_len;
            // Since we moved the block, update the indices
            start_calc_idx = hole_idx;
            let end_calc_idx = hole_idx + block_len - 1;
            let new_hole_idx = end_calc_idx + 1;
            // push the new hole in the correct spot
            if remaining_space > 0 {
                holes[remaining_space].push(Reverse(new_hole_idx));
            }
        }

        // Calculate the checksum addition
        for v in 0..block_len {
            checksum += (start_calc_idx + v) * block_val;
        }

        // Update block_val
        if i > 0 {
            block_val -= 1;
        }
    }

    checksum
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "2333133121414131402";

    #[test]
    fn test_part_one() {
        let ans = 1928;
        assert_eq!(ans, solve_part1(EXAMPLE));
    }
    #[test]
    fn test_part_two() {
        let ans = 2858;
        assert_eq!(ans, solve_part2(EXAMPLE));
    }
}
