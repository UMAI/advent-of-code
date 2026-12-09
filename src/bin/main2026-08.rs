use std::fs;

fn main() {
    let content = fs::read_to_string("inputs/2026/08_input.txt").unwrap();
    let mut lines = content.lines();
    let seed = &lines.next().unwrap().trim_end()[6..];
    let mut pass_start: u64 = lines.next().unwrap().trim_end()[16..].parse().unwrap();
    pass_start += 100000000000000;
    let pass_length: u64 = lines.next().unwrap().trim_end()[17..].parse().unwrap();
    println!("Seed: {seed}, password start: {pass_start}, password length: {pass_length}");

    let step_which_generates_password_chunk =
        ((1 as f64 + 8 as f64 * (pass_start - seed.len() as u64) as f64).sqrt() - 1 as f64)
            / 2 as f64;
    println!(
        "Step that generated password chunk is {}",
        step_which_generates_password_chunk.round() as u64
    )

    // let mut step: usize = 0;
    // let mut start_index: u64 = 0;
    // let mut pass_str: String = String::from(seed);
    // while start_index + (pass_str.len() as u64) < pass_start + pass_length {
    //     if step >= 1 {
    //         pass_str = pass_str.chars().skip(step).collect();
    //         start_index += step as u64;
    //     }
    //     let extend_fragment: String = pass_str[..(step + 1)].chars().rev().collect();
    //     pass_str.push_str(&extend_fragment);
    //     step += 1;
    //     println!("Extended and trimmed string is {pass_str}");
    // }

    // let shifted_start: usize = (pass_start - start_index - 1) as usize;
    // let shifted_end: usize = shifted_start + pass_length as usize;
    // let password = &pass_str[shifted_start..shifted_end];
    // println!("Password: {password}");

    // while pass_str.len() < (pass_start + pass_length) as usize {
    //     let extend_fragment: String = pass_str[step..(step + step + 1)].chars().rev().collect();
    //     pass_str.push_str(&extend_fragment);
    //     println!("Extended string to {pass_str}");
    //     step += 1;
    // }
    // println!(
    //     "Password: {}",
    //     &pass_str[(pass_start - 1)..(pass_start + pass_length - 1)]
    // );

    for step in 
}
