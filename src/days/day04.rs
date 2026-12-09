use crate::helpers;

pub fn solve(filename: &str) {
    let input = helpers::read_file(filename);

    let part1;
    let part2;

    let mut grid_part1 = helpers::make_char_grid(&input);
    let mut grid_part2 = helpers::make_char_grid(&input);

    let (rows, cols) = helpers::get_grid_dimensions(&grid_part1);

    let remove_one_turn = |grid: &mut Vec<Vec<_>>| -> u32 {
        let mut removable_coords = vec![];

        for i in 0..rows {
            for j in 0..cols {
                if grid[i][j] != '@' {
                    continue;
                }

                let foo = helpers::get_neighbours_8(i, j, rows, cols);

                if foo.iter().filter(|&&(a, b)| grid[a][b] == '@').count() < 4 {
                    removable_coords.push((i, j));
                }
            }
        }

        removable_coords.iter().for_each(|&(i, j)| grid[i][j] = '.');
        removable_coords.len() as u32
    };

    let recursive_remove = |grid: &mut Vec<Vec<_>>| -> u32 {
        let mut total = 0;

        loop {
            let removed_this_turn = remove_one_turn(grid);
            if removed_this_turn == 0 {
                break;
            } else {
                total += removed_this_turn;
            }
        }

        total
    };

    part1 = remove_one_turn(&mut grid_part1);
    part2 = recursive_remove(&mut grid_part2);

    println!("--- Running for Day 4, file: {filename}.txt ---");
    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}
