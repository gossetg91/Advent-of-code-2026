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
        for rotation in 0..offset {
            for x_start in 0..size_x {
                for y_start in 0..size_y {
                    let x1 = x_start;
                    let y1 = y_start;

                    let x2 = x1 + rotation;
                    let y2 = y1 + offset - rotation;

                    let x3 = x2 + offset - rotation;
                    let y3 = y2 - rotation;

                    let x4 = x3 - rotation;
                    let y4 = y3 - (offset - rotation);

                    if x1 >= size_x || x2 >= size_x || x3 >= size_x || x4 >= size_x ||
                       y1 >= size_y || y2 >= size_y || y3 >= size_y || y4 >= size_y {
                       continue;
                    }

                    if map[x1][y1] && map[x2][y2] && map[x3][y3] && map[x4][y4] {
                        result += 1;
                    }
                }
            }
        }
    }

    println!("{result}")

}
