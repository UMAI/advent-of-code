use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
};

fn main() {
    let content = fs::read_to_string("inputs/2026/06_input.txt").unwrap();
    let mut adjacency_map: HashMap<u64, HashSet<u64>> = HashMap::new();
    for line in content.trim_end().lines() {
        let splits: Vec<&str> = line.split("-").collect();
        let light: u64 = splits[0].parse().unwrap();
        let adjacent_lights: HashSet<u64> =
            splits[1].split(",").map(|s| s.parse().unwrap()).collect();
        adjacency_map
            .entry(light)
            .or_default()
            .extend(&adjacent_lights);
        for adj_light in adjacent_lights {
            adjacency_map.entry(adj_light).or_default().insert(light);
        }
    }
    for (light, adj_lights) in adjacency_map.iter() {
        println!("For light {light} adjacents are {adj_lights:?}");
    }

    let mut min_depth: u64 = u64::MAX;
    let mut central_light: &u64 = &0;
    let mut tree_depths: Vec<(&u64, u64)> = Vec::new();
    for light in adjacency_map.keys() {
        let depth = tree_depth_starting_at(light, &adjacency_map);
        tree_depths.push((light, depth));
        if depth < min_depth {
            min_depth = depth;
            central_light = light;
        }
    }
    tree_depths.sort_by(|a, b| a.1.cmp(&b.1));
    for (light, depth) in tree_depths {
        println!("Depth {depth} for light {light}");
    }
    println!("The light in the center of a grid is {central_light}");

    // 1: (47, 30)
    // 2: (29, 59)
    // 3: (56, 35)
    let grid_size: usize = min_depth as usize;
    let grid = vec![vec![0; grid_size]; grid_size];
}

fn tree_depth_starting_at(starting_light: &u64, adjacency_map: &HashMap<u64, HashSet<u64>>) -> u64 {
    let mut queue: VecDeque<(&u64, u64)> = VecDeque::from([(starting_light, 0)]);
    let mut visited: HashSet<&u64> = HashSet::new();
    let mut max_depth: u64 = 0;
    while !queue.is_empty() {
        let (light, depth) = queue.pop_front().unwrap();
        if depth > max_depth {
            max_depth = depth;
        }
        if visited.contains(light) {
            continue;
        }
        visited.insert(light);
        for adj_light in adjacency_map.get(light).unwrap() {
            if !visited.contains(adj_light) {
                queue.push_back((adj_light, depth + 1));
            }
        }
    }
    return max_depth;
}

fn fill_the_grid(
    light: &u64,
    x: usize,
    y: usize,
    grid: &mut HashMap<(usize, usize), &u64>,
    adjacency_map: &HashMap<u64, HashSet<u64>>,
) {
}
