use itertools::Itertools;

use crate::helpers::{self, is_within_bounds_col};

pub fn solve(filename: &str) {
    let input = helpers::read_file(filename);

    let grid_part1 = helpers::make_char_grid(&input);
    let grid_part2 = helpers::make_char_grid(&input);

    fn simulate_part1(grid: &Vec<Vec<char>>, print: bool) -> u32 {
        let mut grid = grid.clone();
        let mut splits = 0;
        let (rows, cols) = helpers::get_grid_dimensions(&grid);

        for i in 1..rows {
            for j in 0..cols {
                match grid[i - 1][j] {
                    'S' => grid[i][j] = '|',
                    '|' => {
                        if grid[i][j] == '^' {
                            if grid[i][j - 1] == '.' {
                                grid[i][j - 1] = '|';
                            }
                            if grid[i][j + 1] == '.' {
                                grid[i][j + 1] = '|';
                            }
                            splits += 1
                        } else {
                            grid[i][j] = '|'
                        }
                    }
                    _ => {}
                }
            }
        }

        if print {
            helpers::print_grid(&grid);
        }
        splits
    }

    fn simulate_part2(grid: &Vec<Vec<char>>) -> u64 {
        let (rows, cols) = helpers::get_grid_dimensions(&grid);
        let mut timeline_grid = (0..rows)
            .map(|_| (0..cols).map(|_| 0).collect_vec())
            .collect_vec();

        for i in 0..rows - 1 {
            for j in 0..cols {
                match grid[i][j] {
                    'S' => timeline_grid[i + 1][j] += 1,
                    '^' => {
                        if is_within_bounds_col(j as i32 - 1, cols as i32) {
                            timeline_grid[i + 1][j - 1] += timeline_grid[i][j];
                        }
                        if is_within_bounds_col(j as i32 + 1, cols as i32) {
                            timeline_grid[i + 1][j + 1] += timeline_grid[i][j]
                        }
                    }
                    _ => timeline_grid[i + 1][j] += timeline_grid[i][j],
                }
            }
        }

        timeline_grid[rows - 1].iter().sum()
    }

    let part1 = simulate_part1(&grid_part1, false);
    let part2 = simulate_part2(&grid_part2);

    println!("--- Running for Day 7, file: {filename}.txt ---");
    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}
