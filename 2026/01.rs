use std::collections::HashMap;
use std::fs::read_to_string;

const FP: &str = "01.txt";

fn main() {
    let input = read_to_string(FP).expect("unknown path");
    let mut counter: HashMap<i32, usize> = HashMap::new();

    for line in input.lines() {
        let v: i32 = line.parse().expect("unparsable integer");
        *counter.entry(v).or_insert(0) += 1
    }

    let mut most: Vec<_> = counter.into_iter().collect();
    most.sort_unstable_by_key(|&(value, count)| (count, value));

    let vals: Vec<_> = most.iter().map(|(k, _)| *k).collect();
    let [a, b, c, .., x, y, z] = vals.as_slice() else {
        panic!("Need 6 elements")
    };
    // println!("{:?}", [a, b, c, x, y, z]);
    println!("PART 1,  most common: {}", x * y * z);
    println!("PART 2, least common: {}", a * b * c);
}
