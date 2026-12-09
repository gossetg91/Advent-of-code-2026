use std::fs;
use std::collections::HashSet;
use std::collections::VecDeque;

fn get_octal(mut input: i32) -> i32 {
    let mut result = 0;
    let mut multiplier = 1;

    while input > 0 {
        result += (input & 7i32) * multiplier;
        input >>= 3;
        multiplier *= 10
    }
    return result;
}
fn find_replace(input: i32, source: &String, target: &String) -> i32 {
    let in_string = input.to_string();
    return in_string.replace(source, target).parse::<i32>().unwrap();
}

fn main() {
    let input_file = "./input.txt";

    let mut keys : Vec<Box<dyn Fn(i32) -> i32>>= Vec::new();
    for current in fs::read_to_string(input_file).unwrap()
                      .replace(&['\n',']',' '][..], "").split("[").skip(1) {
        if current.chars().nth(0).unwrap() == '*' {
            let parameter = (&current[1..]).parse::<i32>().unwrap();
            keys.push(
                Box::new(move |input : i32| input * parameter)
            );
        } else if current.chars().nth(0).unwrap() == '/' {
            let parameter = (&current[1..]).parse::<i32>().unwrap();
            keys.push(
                Box::new(move |input : i32| input / parameter )
            );
        } else if current == "oct" {
            keys.push(
                Box::new(move |input : i32| get_octal(input) )
            );
        } else if current == "bksp" {
            keys.push(
                Box::new(move |input : i32| input / 10)
            );
        } else if current.len() > 3 {
            let splitted = current.split("->").collect::<Vec::<&str>>();
            let value1 = String::from(splitted[0]);
            let value2 = String::from(splitted[1]);
            keys.push(
                Box::new(move |input : i32| find_replace(input, &value1, &value2))
            );
        } else {
            let value = current.parse::<i32>().unwrap();
            keys.push(
                Box::new(move |input : i32| input * 10 + value)
            );
        }
    }
    // Add no-op for combination of 2/1 keys
    keys.push(Box::new(move |input : i32| input));

    let mut res = 0;
    let mut value_set = HashSet::new();
    let mut open = VecDeque::new();

    open.push_back(0);
    while !open.is_empty() {
        let value = open.pop_front().unwrap();
        for current_op in &keys {
            let new_value : i32 = current_op(value);
            if  new_value < 10000 && value_set.insert(new_value){
                res += new_value;
                open.push_back(new_value);
            }
        }
    }
    println!("{}", res)
}
