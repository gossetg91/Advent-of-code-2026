use std::fs;
use std::cmp::Ordering;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Eq, PartialEq)]
pub struct Value{
    idx : i16,
    count: i32
}

impl PartialOrd for Value {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Value {
    fn cmp(&self, other: &Self) -> Ordering {
        self.count
            .cmp(&other.count)
            .then(self.idx.cmp(&other.idx))
    }
}

fn main(){
    let input_path = "./input.txt";

    let mut loaded_data = Vec::<i16>::new();
    for current_line in fs::read_to_string(input_path).unwrap().lines() {
        loaded_data.push(current_line.parse::<i16>().unwrap());
    }
    loaded_data.sort();

    let mut ordered = BinaryHeap::<Reverse<Value>>::new();
    let mut current_val = -1;
    let mut count = 0;
    for current in loaded_data {
        if current == current_val {
            count += 1;
        } else {
            if current_val != -1 {
                ordered.push(Reverse(Value{idx:current_val, count:count}));
            }

            count = 1;
            current_val = current;
        }
    }
    if current_val != -1 {
        ordered.push(Reverse(Value{idx:current_val, count:count}));
    }

    let mut res:i32 = 1;
    for _i in 0..3 {
        res *= ordered.pop().unwrap().0.idx as i32;
    }

    println!("Result : {res}");
}
