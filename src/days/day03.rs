use crate::helpers;

pub fn solve(filename: &str) {
    let input = helpers::read_file(filename);

    let mut part1 = 0;
    let mut part2 = 0;

    let largest_digit_in_str = |line: &str| -> (u32, usize) {
        let mut largest = (0, 0);

        for (i, x) in line.char_indices() {
            if let Some(d) = x.to_digit(10) {
                if d > largest.0 {
                    largest = (d, i);
                }
            }
        }

        largest
    };

    let largest_joltage_part1 = |line: &str| -> u32 {
        let (x, i) = largest_digit_in_str(&line[0..line.len() - 1]);
        let (y, _) = largest_digit_in_str(&line[i + 1..]);

        x * 10 + y
    };

    let largest_joltage_part2 = |line: &str| -> u64 {
        let mut start_search_range = 0;
        let mut end_search_range = line.len() - 11;
        let mut digits: Vec<u64> = Vec::new();

        for _ in 0..12 {
            let (x, i) = largest_digit_in_str(&line[start_search_range..end_search_range]);
            digits.push(x as u64);
            start_search_range += i + 1;
            end_search_range += 1;
        }

        digits.iter().fold(0, |acc, elem| acc * 10 + elem)
    };

    for line in input.lines() {
        part1 += largest_joltage_part1(line);
        part2 += largest_joltage_part2(line);
    }

    println!("--- Running for Day 3, file: {filename}.txt ---");
    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}

// -----------------------

// use fancy_regex::Regex;

// use crate::helpers;

// pub fn solve(filename: &str) {
//     let input = helpers::read_file(filename);

//     let mut part1 = 0;
//     let mut part2 = 0;

//     // let largest_digit_in_str = |line: &str| -> (u8, usize) {
//     //     line.bytes()
//     //         .enumerate()
//     //         .filter(|(_, b)| *b >= b'1' && *b <= b'9')
//     //         .max_by_key(|(_, b)| *b)
//     //         .map(|(i, b)| (b - b'0', i))
//     //         .expect("No digit found")
//     // };

//     let largest_digit_in_str = |line: &str| -> (u32, usize) {
//         let mut largest = (0, 0);

//         for (i, x) in line.char_indices() {
//             if let Some(d) = x.to_digit(10) {
//                 if d > largest.0 {
//                     largest = (d, i);
//                 }
//             }
//         }

//         largest
//     };

//     let largest_n_digit_number = |line: &str, n: usize| -> u64 {
//         (0..n)
//             .fold(
//                 (0u64, 0usize, line.len() - (n - 1)),
//                 |(acc, start, end), _| {
//                     let (x, i) = largest_digit_in_str(&line[start..end]);
//                     (acc * 10 + x as u64, start + i + 1, end + 1)
//                 },
//             )
//             .0
//     };

//     let largest_joltage_part1 = |line: &str| -> u32 { largest_n_digit_number(line, 2) as u32 };

//     let largest_joltage_part2 = |line: &str| -> u64 { largest_n_digit_number(line, 12) };

//     for line in input.lines() {
//         part1 += largest_joltage_part1(line);
//         part2 += largest_joltage_part2(line);
//     }

//     println!("--- Running for Day 3, file: {filename}.txt ---");
//     println!("Part 1: {part1}");
//     println!("Part 2: {part2}");
// }
