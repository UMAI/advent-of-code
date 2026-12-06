use std::{collections::HashSet, fs};

enum Command {
    APPEND(u64),
    MUL(u64),
    DIV(u64),
    REPLACE(u64, u64),
    OCT,
    BACKSPACE,
}

fn main() {
    let content = fs::read_to_string("inputs/2026/05_input.txt").unwrap();
    let mut commands: Vec<Command> = Vec::new();
    for button in content.trim_end().split(" ") {
        let command_str = button.strip_prefix("[").unwrap().strip_suffix("]").unwrap();
        let command = match command_str {
            "bksp" => Command::BACKSPACE,
            "oct" => Command::OCT,
            s if s.starts_with("*") => Command::MUL(s.strip_prefix("*").unwrap().parse().unwrap()),
            s if s.starts_with("/") => Command::DIV(s.strip_prefix("/").unwrap().parse().unwrap()),
            s if s.contains("->") => {
                let spl: Vec<&str> = s.split("->").collect();
                Command::REPLACE(spl[0].parse().unwrap(), spl[1].parse().unwrap())
            }
            s => Command::APPEND(s.parse().unwrap()),
        };
        commands.push(command);
    }

    let mut achievable_values: HashSet<u64> = HashSet::new();
    achievable_values.insert(0);
    loop {
        let starting_values: HashSet<u64> = achievable_values.iter().copied().collect();
        for value in starting_values.iter() {
            for command in commands.iter() {
                let new_value = execute_command(*value, &command);
                achievable_values.insert(new_value);
            }
        }
        // if achievable values set hasn't changed it's time to stop
        if starting_values
            .symmetric_difference(&achievable_values)
            .count()
            == 0
        {
            break;
        }
    }
    let achievable_sum: u64 = achievable_values.iter().sum();
    println!("Sum of all achievable values is {achievable_sum}");
}

fn execute_command(value: u64, command: &Command) -> u64 {
    let updated_value = match command {
        Command::APPEND(num) => {
            if value == 0 {
                *num
            } else {
                10 * value + (*num)
            }
        }
        Command::MUL(num) => value * (*num),
        Command::DIV(num) => value / (*num),
        Command::REPLACE(from, to) => value
            .to_string()
            .replace(&from.to_string(), &to.to_string())
            .parse()
            .unwrap(),
        Command::OCT => format!("{value:o}").parse().unwrap(),
        Command::BACKSPACE => value / 10,
    };
    if updated_value > 9999 {
        value
    } else {
        updated_value
    }
}
