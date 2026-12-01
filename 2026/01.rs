use std::collections::HashMap;
use std::fs::read_to_string;

const FP: &str = "01.txt";

fn main() {
    let mut counter: HashMap<String, i32> = HashMap::new();

    for line in read_to_string(FP).unwrap().lines() {
        *counter.entry(line.to_owned()).or_insert(0) += 1
    }

    let mut most: Vec<(i32, i32)> = counter
        .into_iter()
        .map(|(k, v)| (v, k.parse::<i32>().unwrap()))
        .collect();

    // super inefficient: sort and get slice :)
    most.sort();
    most.reverse();

    println!("Part One: Most common");
    let prod_most: &i32 = &most[..3].into_iter().map(|(_v, k)| k).product();
    println!("{}", prod_most);

    println!("Part One: Least common");
    most.reverse();
    let prod_least: &i32 = &most[..3].into_iter().map(|(_v, k)| k).product();
    println!("{}", prod_least);

}
