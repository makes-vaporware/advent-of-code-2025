use fancy_regex::Regex;

use crate::helpers;

pub fn solve(filename: &str) {
    let input = helpers::read_file(filename);

    let re_range = Regex::new(r"(\d+)-(\d+)").unwrap();
    let re_part1 = Regex::new(r"^(\d+)(\1)$").unwrap();
    let re_part2 = Regex::new(r"^(\d+)(\1)+$").unwrap();

    let mut part1 = 0;
    let mut part2 = 0;

    for line in input.split(",") {
        let caps_range = re_range.captures(line).unwrap().unwrap();
        let start = caps_range.get(1).unwrap().as_str().parse::<i64>().unwrap();
        let end = caps_range.get(2).unwrap().as_str().parse::<i64>().unwrap();

        for n in start..=end {
            let n_str = &n.to_string();
            if re_part1.is_match(n_str).unwrap() {
                part1 += n;
                part2 += n;
            } else if re_part2.is_match(n_str).unwrap() {
                part2 += n;
            }
        }
    }

    println!("--- Running for Day 2, file: {filename}.txt ---");
    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}
