use std::fs::read_to_string;

const FP: &str = "04.txt";

/// Can the code be squeezed into instructions of this length?
fn can_squeeze(code: &str, size: usize) -> bool {
    let mut map: Vec<char> = vec!['?'; size];
    for (i, c) in code.chars().enumerate() {
        if c == '?' {
            continue;
        }
        let c0 = map[i % size];
        if c0 == '?' {
            map[i % size] = c;
        } else if c0 != c {
            // Mismatch; can't squeeze into this small
            return false;
        }
        // println!("map={map:?}");
    }
    // println!("=== {code} has size {size} ===");
    true
}

fn cost(code: &&str) -> usize {
    (1..=code.len())
        .find(|n: &usize| can_squeeze(*code, *n))
        .expect("Critical failure in squeeze attempt?")
}

fn main() {
    let input = read_to_string(FP).expect("unknown path");

    let codes: Vec<&str> = input.lines().collect();

    let part1: usize = codes.iter().map(cost).sum();
    println!("PART 1: Total cost is {part1}");

    let big_code: &str = &codes.join("");
    let part2 = cost(&big_code);

    println!("PART 2: Total cost is {part2}");
}
