use std::{
    collections::HashMap,
    fs::{self},
};

fn main() {
    // "roygbv roygbv"
    // r=0, o=1, y=2, g=3, b=4, v=5
    let waypoint_index: HashMap<char, i8> =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    let program = fs::read_to_string("inputs/2026/02_input.txt").unwrap();
    let mut prev_waypoint = 'r';
    let mut travel_distance: u64 = 0;
    let mut waypoint_counts: HashMap<char, u64> = HashMap::new();
    for waypoint in program.trim_end().chars() {
        *waypoint_counts.entry(waypoint).or_default() += 1;
        travel_distance += distance_between_waypoints(&prev_waypoint, &waypoint, &waypoint_index);
        prev_waypoint = waypoint;
    }
    println!("Total travel distance is {travel_distance}");

    prev_waypoint = 'r';
    let mut maximized_distance: u64 = 0;
    loop {
        maximized_distance += waypoint_counts[&prev_waypoint] * 6;
        waypoint_counts
            .entry(prev_waypoint)
            .and_modify(|count| *count = 0);
        let mut farthest_next: char = prev_waypoint;
        let mut max_distance_to_next: u64 = 0;
        for next_waypoint in waypoint_counts.keys() {
            if *next_waypoint != prev_waypoint
                && waypoint_counts[next_waypoint] > 0
                && distance_between_waypoints(&prev_waypoint, next_waypoint, &waypoint_index)
                    > max_distance_to_next
            {
                farthest_next = *next_waypoint;
                max_distance_to_next =
                    distance_between_waypoints(&prev_waypoint, next_waypoint, &waypoint_index)
            }
        }
        if farthest_next == prev_waypoint {
            break;
        }
        maximized_distance += max_distance_to_next;
        prev_waypoint = farthest_next;
        waypoint_counts
            .entry(farthest_next)
            .and_modify(|count| *count -= 1);
    }
    println!("Maximized distance after rearranging the program is {maximized_distance}");
}

fn distance_between_waypoints(
    src_waypoint: &char,
    dst_waypoint: &char,
    waypoint_index: &HashMap<char, i8>,
) -> u64 {
    let mut diff = waypoint_index[&dst_waypoint] - waypoint_index[&src_waypoint];
    if diff <= 0 {
        diff += 6;
    }
    diff as u64
}
