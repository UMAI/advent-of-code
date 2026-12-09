use std::{
    collections::{HashMap, VecDeque},
    fs,
};

#[derive(Debug)]
enum Instruction<'a> {
    At(i32, i32),
    Between(&'a str, &'a str),
    AtWithRespectTo(&'a str, i32, i32),
    InvertedBetween(&'a str, &'a str),
}

fn main() {
    let content = fs::read_to_string("inputs/2026/07_input.txt").unwrap();
    let mut location_instructions: HashMap<&str, Vec<Instruction>> = HashMap::new();
    for line in content.trim_end().lines() {
        if line.contains("is at") {
            let splits: Vec<&str> = line.split(" is at ").collect();
            let location = splits[0];
            let coords: Vec<i32> = splits[1].split(",").map(|c| c.parse().unwrap()).collect();
            location_instructions
                .entry(location)
                .or_default()
                .push(Instruction::At(coords[0], coords[1]));
        } else if line.contains("is between") {
            let splits: Vec<&str> = line.split(" is between ").collect();
            let location = splits[0];
            let between_locations: Vec<&str> = splits[1].split(" and ").collect();
            let left_location = between_locations[0];
            let right_location = between_locations[1];
            location_instructions
                .entry(location)
                .or_default()
                .push(Instruction::Between(left_location, right_location));
            location_instructions
                .entry(left_location)
                .or_default()
                .push(Instruction::InvertedBetween(location, right_location));
            location_instructions
                .entry(right_location)
                .or_default()
                .push(Instruction::InvertedBetween(location, left_location));
        } else {
            let splits: Vec<&str> = line.split(" is ").collect();
            let location = splits[0];
            let subsplits: Vec<&str> = splits[1].split(" from ").collect();
            let coords: Vec<i32> = subsplits[0]
                .split(",")
                .map(|c| c.parse().unwrap())
                .collect();
            let with_respect_to_location = subsplits[1];
            location_instructions
                .entry(location)
                .or_default()
                .push(Instruction::AtWithRespectTo(
                    with_respect_to_location,
                    coords[0],
                    coords[1],
                ));
            location_instructions
                .entry(with_respect_to_location)
                .or_default()
                .push(Instruction::AtWithRespectTo(
                    location, -coords[0], -coords[1],
                ));
        }
    }

    let mut queue: VecDeque<(&str, &Vec<Instruction>)> = VecDeque::new();
    let mut location_coords: HashMap<&str, (i32, i32)> = HashMap::new();
    queue.push_back(("SHOVEL", location_instructions.get("SHOVEL").unwrap()));
    queue.push_back(("X", location_instructions.get("X").unwrap())); // barrel is hidden under X
    println!(
        "Instructions for SHOVEL: {:#?}",
        location_instructions.get("SHOVEL").unwrap()
    );
    println!(
        "Instructions for X: {:#?}",
        location_instructions.get("X").unwrap()
    );
    while !queue.is_empty() {
        let (location, instructions) = queue.pop_front().unwrap();
        println!("Popped {location}, queue size: {}", queue.len());
        if location_coords.contains_key(location) {
            continue;
        }
        let mut inserted_coords = false;
        for instruction in instructions {
            match instruction {
                Instruction::At(x, y) => {
                    location_coords.insert(location, (*x, *y));
                    inserted_coords = true;
                    println!("Inserted coords for {location}");
                }
                Instruction::AtWithRespectTo(other_location, dx, dy) => {
                    if !location_coords.contains_key(other_location) {
                        if queue
                            .iter()
                            .find_map(|entry| {
                                if entry.0 == *other_location {
                                    Some(entry.0)
                                } else {
                                    None
                                }
                            })
                            .is_none()
                        {
                            queue.push_front((
                                other_location,
                                location_instructions.get(other_location).unwrap(),
                            ));
                            println!("AtWithRespectTo: Pushed {other_location} to the queue");
                        }
                        continue;
                    }
                    let (x, y) = location_coords.get(other_location).unwrap();
                    location_coords.insert(location, (x + dx, y + dy));
                    inserted_coords = true;
                    println!("Inserted coords for {location}");
                }
                Instruction::Between(location1, location2) => {
                    if !location_coords.contains_key(location1)
                        || !location_coords.contains_key(location2)
                    {
                        if !location_coords.contains_key(location1)
                            && queue
                                .iter()
                                .find_map(|entry| {
                                    if entry.0 == *location1 {
                                        Some(entry.0)
                                    } else {
                                        None
                                    }
                                })
                                .is_none()
                        {
                            queue.push_front((
                                location1,
                                location_instructions.get(location1).unwrap(),
                            ));
                            println!("Between: Pushed {location1} to the queue");
                        }
                        if !location_coords.contains_key(location2)
                            && queue
                                .iter()
                                .find_map(|entry| {
                                    if entry.0 == *location2 {
                                        Some(entry.0)
                                    } else {
                                        None
                                    }
                                })
                                .is_none()
                        {
                            queue.push_front((
                                location2,
                                location_instructions.get(location2).unwrap(),
                            ));
                            println!("Between: Pushed {location2} to the queue");
                        }
                        continue;
                    }
                    let (x1, y1) = location_coords.get(location1).unwrap();
                    let (x2, y2) = location_coords.get(location2).unwrap();
                    location_coords.insert(location, ((x1 + x2) / 2, (y1 + y2) / 2));
                    inserted_coords = true;
                    println!("Inserted coords for {location}");
                }
                Instruction::InvertedBetween(middle, left_or_right) => {
                    if !location_coords.contains_key(middle)
                        || !location_coords.contains_key(left_or_right)
                    {
                        if !location_coords.contains_key(middle)
                            && queue
                                .iter()
                                .find_map(|entry| {
                                    if entry.0 == *middle {
                                        Some(entry.0)
                                    } else {
                                        None
                                    }
                                })
                                .is_none()
                        {
                            queue.push_front((middle, location_instructions.get(middle).unwrap()));
                            println!("InvertedBetween: Pushed {middle} to the queue");
                        }
                        if !location_coords.contains_key(left_or_right)
                            && queue
                                .iter()
                                .find_map(|entry| {
                                    if entry.0 == *left_or_right {
                                        Some(entry.0)
                                    } else {
                                        None
                                    }
                                })
                                .is_none()
                        {
                            queue.push_front((
                                left_or_right,
                                location_instructions.get(left_or_right).unwrap(),
                            ));
                            println!("InvertedBetween: Pushed {left_or_right} to the queue");
                        }
                        continue;
                    }
                    let (x_m, y_m) = location_coords.get(middle).unwrap();
                    let (x_lr, y_lr) = location_coords.get(left_or_right).unwrap();
                    location_coords.insert(location, (2 * x_m - x_lr, 2 * y_m - y_lr));
                    inserted_coords = true;
                    println!("Inserted coords for {location}");
                }
            };
            if inserted_coords {
                break;
            }
        }
        if !inserted_coords {
            queue.push_back((location, instructions));
            println!("Pushed {location} back to the queue");
        }

        if location_coords.contains_key("SHOVEL") && location_coords.contains_key("X") {
            break;
        }
    }

    let (shovel_x, shovel_y) = location_coords.get("SHOVEL").unwrap();
    let (barrel_x, barrel_y) = location_coords.get("X").unwrap();
    println!("The coordinates of the SHOVEL are ({shovel_x}, {shovel_y})");
    println!("The coordinates of the barrel are ({barrel_x}, {barrel_y})");
}
