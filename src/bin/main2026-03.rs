use std::cmp;
use std::fs;

fn main() {
    let contents = fs::read_to_string("inputs/2026/03_input.txt").unwrap();
    let mut map: Vec<Vec<char>> = Vec::new();
    for line in contents.lines() {
        let row: Vec<char> = line.trim_end().chars().collect();
        map.push(row);
    }

    let mut squares_num: u64 = 0;
    let mut rotated_squares_num: u64 = 0;
    for (row_index, row) in map.iter().enumerate() {
        for (col_index, c) in row.iter().enumerate() {
            if *c != '#' {
                continue;
            }
            let max_square = cmp::min(row.len() - col_index, map.len() - row_index) - 1;
            for square_side in 1..=max_square {
                if row[col_index + square_side] == '#'
                    && map[row_index + square_side][col_index] == '#'
                    && map[row_index + square_side][col_index + square_side] == '#'
                {
                    squares_num += 1;
                }
            }

            // for the current vertex we count all rotated squares where this vertex is the topmost
            // this way we avoid repetitions
            let max_rotated_square = map.len() - row_index - 1;
            // sum of offsets by both axes
            for dxy in 2..=max_rotated_square {
                for dy in 1..=(dxy - 1) {
                    let dx = dxy - dy;
                    if (col_index + dy < row.len() && map[row_index + dx][col_index + dy] == '#')
                        && (col_index >= dx && map[row_index + dy][col_index - dx] == '#')
                        && (map[row_index + dx + dy][col_index + dy - dx] == '#')
                    {
                        rotated_squares_num += 1;
                    }
                }
            }
        }
    }
    let total_squares = squares_num + rotated_squares_num;
    println!(
        "Map contains {squares_num} normal squares and {rotated_squares_num} rotated squares. Total: {total_squares}"
    );
}

// . . . . . # . . . . .
// . . . . . . . . . # .
// . . . . . . . . . . .
// . . . . . . . . . . .
// . . . . # . . . . . .
// . . . . . . . . # . .

// . . . . . # . . . . .
// . . . . . . . . . . .
// . . . . . . . . # . .
// . . . # . . . . . . .
// . . . . . . . . . . .
// . . . . . . # . . . .

// . . . . . # . . . . .
// . . . . . . . . . . .
// . . # . . . . . . . .
// . . . . . . . # . . .
// . . . . . . . . . . .
// . . . . # . . . . . .

// . . . . . # . . . . .
// . # . . . . . . . . .
// . . . . . . . . . . .
// . . . . . . . . . . .
// . . . . . . # . . . .
// . . # . . . . . . . .
