use std::{
    collections::{HashMap, HashSet},
    fs,
};

enum Direction {
    LEFT,
    TOP,
    RIGHT,
    BOTTOM,
}

fn main() {
    let content = fs::read_to_string("inputs/2026/09_test_input.txt").unwrap();
    let mut board: Vec<Vec<char>> = Vec::new();
    for line in content.trim_end().lines() {
        board.push(line.trim_end().chars().collect());
    }

    loop {
        let mut changes_made: usize = 0;
        for row in 0..board.len() {
            for col in 0..board[row].len() {
                if board[row][col] == '.' {
                    if (has_to_connect_to(row, col, Direction::LEFT, &board)
                        && has_to_connect_to(row, col, Direction::TOP, &board))
                        || (!can_connect_to(row, col, Direction::RIGHT, &board)
                            && !can_connect_to(row, col, Direction::BOTTOM, &board))
                    {
                        board[row][col] = 'J';
                        changes_made += 1;
                    } else if (has_to_connect_to(row, col, Direction::LEFT, &board)
                        && has_to_connect_to(row, col, Direction::RIGHT, &board))
                        || (!can_connect_to(row, col, Direction::TOP, &board)
                            && !can_connect_to(row, col, Direction::BOTTOM, &board))
                    {
                        board[row][col] = '-';
                        changes_made += 1;
                    } else if (has_to_connect_to(row, col, Direction::LEFT, &board)
                        && has_to_connect_to(row, col, Direction::BOTTOM, &board))
                        || (!can_connect_to(row, col, Direction::TOP, &board)
                            && !can_connect_to(row, col, Direction::RIGHT, &board))
                    {
                        board[row][col] = '7';
                        changes_made += 1;
                    } else if (has_to_connect_to(row, col, Direction::TOP, &board)
                        && has_to_connect_to(row, col, Direction::RIGHT, &board))
                        || (!can_connect_to(row, col, Direction::LEFT, &board)
                            && !can_connect_to(row, col, Direction::BOTTOM, &board))
                    {
                        board[row][col] = 'L';
                        changes_made += 1;
                    } else if (has_to_connect_to(row, col, Direction::TOP, &board)
                        && has_to_connect_to(row, col, Direction::BOTTOM, &board))
                        || (!can_connect_to(row, col, Direction::LEFT, &board)
                            && !can_connect_to(row, col, Direction::RIGHT, &board))
                    {
                        board[row][col] = '|';
                        changes_made += 1;
                    } else if (has_to_connect_to(row, col, Direction::RIGHT, &board)
                        && has_to_connect_to(row, col, Direction::BOTTOM, &board))
                        || (!can_connect_to(row, col, Direction::LEFT, &board)
                            && !can_connect_to(row, col, Direction::TOP, &board))
                    {
                        board[row][col] = 'F';
                        changes_made += 1;
                    }
                }
            }
        }
        if changes_made == 0 {
            break;
        }
    }

    println!(
        "Total microseconds needed to print the unfinished board: {}",
        microseconds_to_print(&board)
    );

    // part 2
    let mut possible_traces_map: HashMap<(usize, usize), HashSet<char>> = HashMap::new();
    for row in 0..board.len() {
        for col in 0..board[row].len() {
            if board[row][col] == '.' {
                let mut possible_traces: HashSet<char> =
                    possible_traces_for_direction(row, col, Direction::LEFT, &board);
                possible_traces = possible_traces
                    .intersection(&possible_traces_for_direction(
                        row,
                        col,
                        Direction::TOP,
                        &board,
                    ))
                    .cloned()
                    .collect();
                possible_traces = possible_traces
                    .intersection(&possible_traces_for_direction(
                        row,
                        col,
                        Direction::RIGHT,
                        &board,
                    ))
                    .cloned()
                    .collect();
                possible_traces = possible_traces
                    .intersection(&possible_traces_for_direction(
                        row,
                        col,
                        Direction::BOTTOM,
                        &board,
                    ))
                    .cloned()
                    .collect();
                possible_traces_map
                    .entry((row, col))
                    .or_default()
                    .extend(possible_traces);
            }
        }
    }

    // recursively try to choose options to fill the whole board?
}

fn can_connect_to(row: usize, col: usize, direction: Direction, board: &Vec<Vec<char>>) -> bool {
    match direction {
        Direction::LEFT => col > 0 && ['.', '-', 'L', 'F'].contains(&board[row][col - 1]),
        Direction::TOP => row > 0 && ['.', '|', '7', 'F'].contains(&board[row - 1][col]),
        Direction::RIGHT => {
            col < board[row].len() - 1 && ['.', '-', 'J', '7'].contains(&board[row][col + 1])
        }
        Direction::BOTTOM => {
            row < board.len() - 1 && ['.', '|', 'L', 'J'].contains(&board[row + 1][col])
        }
    }
}

fn has_to_connect_to(row: usize, col: usize, direction: Direction, board: &Vec<Vec<char>>) -> bool {
    match direction {
        Direction::LEFT => col > 0 && ['-', 'L', 'F'].contains(&board[row][col - 1]),
        Direction::TOP => row > 0 && ['|', '7', 'F'].contains(&board[row - 1][col]),
        Direction::RIGHT => {
            col < board[row].len() - 1 && ['-', 'J', '7'].contains(&board[row][col + 1])
        }
        Direction::BOTTOM => {
            row < board.len() - 1 && ['|', 'L', 'J'].contains(&board[row + 1][col])
        }
    }
}

fn microseconds_to_print(board: &Vec<Vec<char>>) -> u64 {
    let microseconds_per_trace: HashMap<char, u64> =
        HashMap::from([('|', 2), ('-', 3), ('F', 5), ('7', 7), ('L', 11), ('J', 13)]);
    let mut total_microseconds: u64 = 0;
    for row_index in 0..board.len() {
        for col_index in 0..board[row_index].len() {
            print!("{}", board[row_index][col_index]);
            if !['#', '.'].contains(&board[row_index][col_index]) {
                let multiplier: u64 = (1 + row_index + 1000 * col_index) as u64;
                total_microseconds +=
                    multiplier * microseconds_per_trace[&board[row_index][col_index]];
            }
        }
        print!("\n");
    }
    total_microseconds
}

fn possible_traces_for_direction(
    row: usize,
    col: usize,
    direction: Direction,
    board: &Vec<Vec<char>>,
) -> HashSet<char> {
    match direction {
        Direction::LEFT => {
            if has_to_connect_to(row, col, Direction::LEFT, board) {
                HashSet::from(['J', '-', '7'])
            } else if !can_connect_to(row, col, Direction::LEFT, board) {
                HashSet::from(['|', 'L', 'F'])
            } else {
                HashSet::from(['J', '-', '7', '|', 'L', 'F'])
            }
        }
        Direction::TOP => {
            if has_to_connect_to(row, col, Direction::TOP, board) {
                HashSet::from(['J', '|', 'L'])
            } else if !can_connect_to(row, col, Direction::TOP, board) {
                HashSet::from(['7', '-', 'F'])
            } else {
                HashSet::from(['J', '-', '7', '|', 'L', 'F'])
            }
        }
        Direction::RIGHT => {
            if has_to_connect_to(row, col, Direction::RIGHT, board) {
                HashSet::from(['L', '-', 'F'])
            } else if !can_connect_to(row, col, Direction::RIGHT, board) {
                HashSet::from(['J', '|', '7'])
            } else {
                HashSet::from(['J', '-', '7', '|', 'L', 'F'])
            }
        }
        Direction::BOTTOM => {
            if has_to_connect_to(row, col, Direction::BOTTOM, board) {
                HashSet::from(['7', '|', 'F'])
            } else if !can_connect_to(row, col, Direction::BOTTOM, board) {
                HashSet::from(['J', '-', 'L'])
            } else {
                HashSet::from(['J', '-', '7', '|', 'L', 'F'])
            }
        }
    }
}
