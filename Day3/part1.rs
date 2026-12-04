use std::fs;

fn main() {
    let input_file = "./input.txt";

    let mut map = Vec::<Vec::<bool>>::new();
    for current_line in fs::read_to_string(input_file).unwrap().lines() {
        map.push(Vec::<bool>::new());
        if current_line == "" { continue; }

        for current_char in current_line.chars() {
            map.last_mut().expect("S/O").push(current_char == '#');
        }
    }
    let size_x = map.len();
    let size_y = map.first().expect("S/O").len();

    let mut result = 0;
    for offset in 1..size_x {
        for x_start in 0..(size_x - offset){
            for y_start in 0..(size_y - offset) {
                let x_offsetted = x_start + offset;
                let y_offsetted = y_start + offset;

                if map[x_start][y_start] && map[x_offsetted][y_start]
                && map[x_start][y_offsetted] && map[x_offsetted][y_offsetted] {
                    result += 1
                }
            }
        }
    }

    println!("{result}")

}
