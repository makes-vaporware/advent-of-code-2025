use crate::helpers;

pub fn solve(filename: &str) {
    let input = helpers::read_file(filename);

    let cephalopod_math_part1 = |input: &String| -> u64 {
        let mut equations = Vec::new();
        let mut total = 0;

        for line in input.lines() {
            let words = line.split_ascii_whitespace();

            if equations.is_empty() {
                (0..words.clone().count()).for_each(|_| equations.push(Vec::new()));
            }

            for (i, word) in words.enumerate() {
                equations[i].push(word);
            }
        }

        for mut equation in equations {
            let operator = equation.pop().unwrap();
            let numbers = equation.iter().filter_map(|e| e.parse::<u64>().ok());

            let answer: u64 = match operator {
                "+" => numbers.sum(),
                "*" => numbers.product(),
                _ => panic!("Unexpected operator"),
            };

            total += answer;
        }

        total
    };

    let cephalopod_math_part2 = |input: &String| -> u64 {
        let grid = helpers::make_char_grid(input);
        let (max_i, max_j) = helpers::get_grid_dimensions(&grid);
        let mut total = 0;

        let mut current_numbers: Vec<u64> = Vec::new();
        let mut current_operator = '+';

        for j in 0..max_j {
            if !grid[max_i - 1][j].is_whitespace() {
                match current_operator {
                    '+' => total += current_numbers.iter().sum::<u64>(),
                    '*' => total += current_numbers.iter().product::<u64>(),
                    _ => panic!("Unexpected operator"),
                };

                current_numbers.clear();
                current_operator = grid[max_i - 1][j];
            }

            let mut current_number = 0;

            for i in 0..max_i - 1 {
                if let Some(d) = grid[i][j].to_digit(10) {
                    current_number = current_number * 10 + d;
                }
            }

            if current_number != 0 {
                current_numbers.push(current_number as u64);
            }
        }

        // my code is rigged up in a way that the last calculation needs to be manually triggered
        match current_operator {
            '+' => total += current_numbers.iter().sum::<u64>(),
            '*' => total += current_numbers.iter().product::<u64>(),
            _ => panic!("Unexpected operator"),
        };

        total
    };

    let part1 = cephalopod_math_part1(&input);
    let part2 = cephalopod_math_part2(&input);

    println!("--- Running for Day 6, file: {filename}.txt ---");
    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}
