use std::fs;
use std::collections::HashMap;

fn main() {
    let file_path = "./input.txt";
    let mut char_data = fs::read_to_string(file_path).unwrap().chars().collect::<Vec<char>>();
    char_data.sort();

    let mut char_map = HashMap::new();
    let mut previous_char = '\0';
    let mut count = 1;
    for current in char_data {
        if current == '\n' { continue }

        if current != previous_char {
            if previous_char != '\0' { char_map.insert(previous_char, count); }
            count = 1;
            previous_char = current;
        } else { count += 1; }
    }
    if previous_char != '\0' { char_map.insert(previous_char, count); }

    let color_sequence = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut current_idx = 0;

    let mut result = char_map[&'r'] * 6;
    char_map.entry('r').insert_entry(0);

    let mut finished = false;
    while !finished {
        let mut offset = 5;
        while offset > 0 {
            let current_key = color_sequence[(current_idx + offset) % 6];
            if char_map.contains_key(&current_key) && char_map[&current_key] > 0 {
                break;
            }
            offset -= 1;
        }
        if offset == 0 {
            finished = true;
            continue;
        }

        current_idx = (current_idx + offset) % 6;
        result += (char_map[&color_sequence[current_idx]] - 1) * 6 + offset;
        char_map.entry(color_sequence[current_idx]).insert_entry(0);
    }

    println!("{0}", result);
}
