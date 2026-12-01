use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::println;

fn main() {
    let file = File::open("inputs/2026/01_input.txt").expect("Can't open file");
    let reader = BufReader::new(file);

    let mut frequency: HashMap<u16, u16> = HashMap::new();
    for line in reader.lines() {
        let str = line.expect("Couldn't read line");
        if str.is_empty() {
            break;
        }
        let cur_num: u16 = str.parse::<u16>().expect("Couldn't parse number");
        *frequency.entry(cur_num).or_insert(0) += 1;
    }

    let mut most_common: u16 = 0;
    let mut second_most_common: u16 = 0;
    let mut third_most_common: u16 = 0;
    let mut least_common: u16 = 0;
    let mut second_least_common: u16 = 0;
    let mut third_least_common: u16 = 0;
    for (num, freq) in frequency.iter() {
        if *freq > *frequency.get(&most_common).unwrap_or(&0) {
            third_most_common = second_most_common;
            second_most_common = most_common;
            most_common = *num;
        } else if *freq > *frequency.get(&second_most_common).unwrap_or(&0) {
            third_most_common = second_most_common;
            second_most_common = *num;
        } else if *freq > *frequency.get(&third_most_common).unwrap_or(&0) {
            third_most_common = *num;
        }

        if *freq < *frequency.get(&least_common).unwrap_or(&u16::MAX) {
            third_least_common = second_least_common;
            second_least_common = least_common;
            least_common = *num;
        } else if *freq < *frequency.get(&second_least_common).unwrap_or(&u16::MAX) {
            third_least_common = second_least_common;
            second_least_common = *num;
        } else if *freq < *frequency.get(&third_least_common).unwrap_or(&u16::MAX) {
            third_least_common = *num;
        }
    }

    println!(
        "Three most common numbers are: {most_common}, {second_most_common} and {third_most_common}"
    );
    let most_common_product: u32 =
        (most_common as u32) * (second_most_common as u32) * (third_most_common as u32);
    println!("Their product is {most_common_product}");

    println!(
        "Three least common numbers are: {least_common}, {second_least_common} and {third_least_common}"
    );
    let least_common_product: u32 =
        (least_common as u32) * (second_least_common as u32) * (third_least_common as u32);
    println!("Their product is {least_common_product}");
}
