use regex::Regex;

use crate::helpers;

pub fn solve(filename: &str) {
    let input = helpers::read_file(filename);

    let re = Regex::new(r"(L|R)(\d+)").unwrap();

    let mut part1 = 0;
    let mut part2 = 0;

    let mut dial = 50;

    let turn_dial = |dial: i32, turn_by: i32| -> (i32, i32) {
        let a = dial + turn_by;
        let b = 100;

        let mut zero_during_rotation = if a > 0 { a / b } else { -1 * a / b };
        let end_dial = (a % b + b) % b;

        if dial > 0 && a < 0 {
            zero_during_rotation += 1
        }

        if end_dial == 0 && zero_during_rotation > 0 {
            zero_during_rotation -= 1
        }

        (zero_during_rotation, end_dial)
    };

    for line in input.lines() {
        let caps = re.captures(line).unwrap();
        let direction = caps.get(1).unwrap().as_str();
        let number = caps.get(2).unwrap().as_str().parse::<i32>().unwrap();

        let turn_by = match direction {
            "L" => number * -1,
            "R" => number,
            _ => {
                panic!("Received direction {}", direction);
            }
        };

        let (zero_during_rotation, end_dial) = turn_dial(dial, turn_by);

        if end_dial == 0 {
            part1 += 1;
            part2 += 1;
        }

        part2 += zero_during_rotation;

        dial = end_dial;
    }

    println!("--- Running for Day 1, file: {filename}.txt ---");
    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}
