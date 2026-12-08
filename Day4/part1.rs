use std::fs;

fn main() {
    let input_file = "./input.txt";

    let mut res = 0;
    for current_line in fs::read_to_string(input_file).unwrap().lines() {
        let char_data : Vec<char> = current_line.chars().collect();
        let line_length = char_data.len();
        let mut best = 0;

        'outer: for span in 1..(line_length + 1) {
            let mut mask : Vec::<char> = std::iter::repeat('?').take(span).collect();
            for i in (0..line_length).step_by(span) {
                for j in 0..span {
                    if i + j >= line_length { break; }
                    let current_char = char_data[i + j];
                    let current_mask = &mut mask[j];

                    if  *current_mask != '?' && current_char != '?' && *current_mask != current_char {
                        continue 'outer;
                    } else if current_char != '?' {
                        *current_mask = current_char;
                    }
                }
            }
            best = span;
            break;
        }
        res += best;
    }
    println!("{res}");
}
