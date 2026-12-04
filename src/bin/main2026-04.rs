use std::{collections::HashSet, fs, time::Instant};

fn main() {
    let content = fs::read_to_string("inputs/2026/04_input.txt").unwrap();
    let mut total_instructions_required = 0;
    let mut huge_barcode = String::from("");
    for line in content.lines() {
        let barcode = line.trim_end();
        total_instructions_required += shortest_instructions_sequence_v2(barcode);
        huge_barcode.push_str(barcode);
    }
    let instructions_for_huge_barcode = shortest_instructions_sequence_v2(&huge_barcode);
    println!("Total instructions required for separate barcodes: {total_instructions_required}");
    println!("Instructions required for the one huge barcode: {instructions_for_huge_barcode}");
}

fn shortest_instructions_sequence_v2(barcode: &str) -> usize {
    let mut unique_colors: HashSet<char> = HashSet::new();
    for c in barcode.chars() {
        if c != '?' {
            unique_colors.insert(c);
        }
    }
    // if barcode consists only of '?' then 1 repeating instruction/color is enough to produce it
    if unique_colors.is_empty() {
        return 1;
    }

    // iterate over possible values for instruction sequence length
    // we could start from 1 but it can't go lower than the number of unique colors in a barcode
    // so why not shave off a few iterations
    for sequence_len in unique_colors.len()..=barcode.len() {
        let start = Instant::now();
        let mut instruction_seq: Vec<char> = barcode.chars().take(sequence_len).collect();
        let mut instruction_seq_matches = true;
        // iterate over the barcode comparing colors to the colors in the appropriate position in the instruction set
        // if there was a '?' in the instruction set it will be replaced with the first non-'?' element
        // from the appropriate position later in the barcode
        // to make sure that two or more different colors don't match with the same '?' in the instruction set
        for (index, color) in barcode.chars().skip(sequence_len).enumerate() {
            if instruction_seq[index % sequence_len] == '?' && color != '?' {
                instruction_seq[index % sequence_len] = color;
                continue;
            }
            if color == '?' {
                continue;
            }
            if color != instruction_seq[index % sequence_len] {
                instruction_seq_matches = false;
                break;
            }
        }
        let elapsed_ms = start.elapsed().as_micros();
        println!("Checked sequence length {sequence_len} in {elapsed_ms} microseconds");
        if instruction_seq_matches {
            return sequence_len;
        }
    }

    return barcode.len();
}

// first pass - very slow
fn shortest_instructions_sequence(barcode: &str) -> usize {
    let mut unique_colors: HashSet<char> = HashSet::new();
    for c in barcode.chars() {
        if c != '?' {
            unique_colors.insert(c);
        }
    }
    if unique_colors.is_empty() {
        return 1;
    }

    for sequence_len in unique_colors.len()..=barcode.len() {
        let start = Instant::now();
        let mut instruction_seq = String::from("");
        for (index, instruction) in barcode.chars().take(sequence_len).enumerate() {
            if instruction == '?' {
                let mut next_index = index + sequence_len;
                loop {
                    match barcode.chars().nth(next_index) {
                        Some('?') => next_index += sequence_len,
                        Some(color) => {
                            instruction_seq.push(color);
                            break;
                        }
                        None => {
                            instruction_seq.push('?');
                            break;
                        }
                    }
                }
            } else {
                instruction_seq.push(instruction);
            }
        }
        let time_building_instruction_seq = start.elapsed();
        let mut instruction_seq_matches = true;
        let original_barcode = barcode.chars();
        let repeated_instructions = instruction_seq.repeat(barcode.len() / sequence_len + 1);
        let rebuilt_barcode = repeated_instructions.chars().take(barcode.len());
        for (original, rebuilt) in original_barcode.zip(rebuilt_barcode) {
            if original != '?' && original != rebuilt {
                instruction_seq_matches = false;
                break;
            }
        }

        let time_comparing = start.elapsed() - time_building_instruction_seq;
        let time_instr = time_building_instruction_seq.as_millis();
        let time_comp = time_comparing.as_millis();
        println!(
            "Verifying where sequence length {sequence_len} is enough to build a barcode, time spent building instruction sequence: {time_instr}ms, time spend comparing: {time_comp}ms"
        );
        if instruction_seq_matches {
            return sequence_len;
        }
    }

    return barcode.len();
}
