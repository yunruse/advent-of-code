use std::fs::read_to_string;

const FP: &str = "02.txt";

// r is at the end as its index is the same modulo 6
// but for Part 2 will sort first
const WAYPOINTS: &[char] = &['_', 'o', 'y', 'g', 'b', 'v', 'r'];

fn distance(src: i32, dst: i32) -> i32 {
    (dst - src - 1).rem_euclid(6) + 1
}

fn total_distance(vec: &Vec<i32>) -> i32 {
    let mut pos = 0;
    vec.iter()
        .map(|&x| {
            let result = distance(pos, x);
            pos = x;
            result
        })
        .sum()
}

fn main() {
    let input = read_to_string(FP).expect("unknown path");
    let vec: Vec<i32> = input
        .chars()
        .map(|c| WAYPOINTS.iter().position(|x| x == &c).expect("bad char") as i32)
        .collect();

    // Part 1: sum of "distance" (really just modulo indices)
    println!("Part 1: {}", total_distance(&vec));

    // Part 2: Maximum traversal
    // Most optimal is to stay witin the colour, i.e. sort by reverse order: RVBGYO.
    // So let's sort that way!

    let mut vec = vec;
    vec.sort();
    vec.reverse();
    println!("Part 2: {}", total_distance(&vec));
}
