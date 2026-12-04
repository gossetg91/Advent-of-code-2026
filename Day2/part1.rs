use std::fs;

fn main() {
    let color_sequence = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut current_idx = 0;
    let mut move_count = 0;

    let file_path = "./input.txt";
    for current_char in fs::read_to_string(file_path).unwrap().chars() {
        if current_char == '\n' {
            continue
        }

        move_count += 1;
        current_idx += 1;
        current_idx %= 6;

        while color_sequence[current_idx] != current_char {
            move_count += 1;
            current_idx += 1;
            current_idx %= 6;
        }
    }
    println!("Total move: {move_count}");

}
