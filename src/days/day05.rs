use std::cmp;

use itertools::Itertools;

use crate::helpers;

pub fn solve(filename: &str) {
    let input = helpers::read_file(filename);
    let mut lines = input.lines();

    let mut part1 = 0u64;
    let mut part2 = 0u64;

    let mut fresh_ranges = Vec::new();

    fn merge_ranges(ranges: Vec<(u64, u64)>, new_range: (u64, u64)) -> Vec<(u64, u64)> {
        let mut old_ranges = ranges.into_iter();
        let mut new_ranges = Vec::new();
        let (c, d) = new_range;

        loop {
            let (a, b) = match old_ranges.next() {
                Some(r) => r,
                None => {
                    new_ranges.push((c, d));
                    break;
                }
            };

            if d < a {
                new_ranges.push((c, d));
                new_ranges.push((a, b));
                new_ranges.extend(old_ranges);
                break;
            } else if b < c {
                new_ranges.push((a, b));
            } else {
                let new_range = (cmp::min(a, c), cmp::max(b, d));
                new_ranges.extend(merge_ranges(old_ranges.collect_vec(), new_range).iter());
                break;
            }
        }

        new_ranges
    }

    for line in lines.take_while_ref(|l| !l.is_empty()) {
        let range_bounds = line.split("-").collect_vec();
        let start = range_bounds[0].parse::<u64>().unwrap();
        let end = range_bounds[1].parse::<u64>().unwrap();
        let range = (start, end);

        fresh_ranges = merge_ranges(fresh_ranges, range);
    }

    lines.next();

    for line in lines {
        let n = line.parse::<u64>().unwrap();

        if fresh_ranges.iter().any(|&(a, b)| a <= n && n <= b) {
            part1 += 1;
        }
    }

    fresh_ranges.iter().for_each(|(a, b)| {
        part2 += b - a + 1;
    });

    println!("--- Running for Day 5, file: {filename}.txt ---");
    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}
