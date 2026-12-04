use std::fs::read_to_string;

const FP: &str = "0.txt";

fn main() {
    let input = read_to_string(FP).expect("unknown path");

    println!("PART 1: {}");
}
