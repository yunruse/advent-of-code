use std::collections::{HashSet, VecDeque};
use std::fs::read_to_string;

/// Apply one instruction to a number.
fn apply(x: i32, instruction: &str) -> i32 {
    let instr = instruction.trim_prefix("[").trim_suffix("]");
    if instr == "oct" {
        format!("{x:o}").parse().unwrap()
    } else if instr == "bksp" {
        x / 10
    } else if let Some(a0) = instr.strip_prefix('*') {
        let a: i32 = a0.parse().unwrap();
        x * a
    } else if let Some(a0) = instr.strip_prefix('/') {
        let a: i32 = a0.parse().unwrap();
        x / a
    } else if let Some((a, b)) = instr.split_once("->") {
        x.to_string().replace(a, b).parse().unwrap()
    } else {
        let a: i32 = instr.parse().unwrap();
        x * 10 + a
    }
}

fn apply_many(x0: i32, instrs: &[&str]) -> i32 {
    let mut x = x0;
    for i in instrs {
        let x2 = apply(x, i);
        if x2 < 10_000 {
            x = x2;
        }
    }
    x
}

/// All combinations of a certain length.
fn combinations<'a, T: ?Sized>(collection: &[&'a T], length: usize) -> Vec<Vec<&'a T>> {
    if length == 0 {
        return vec![vec![]];
    }
    let mut result = Vec::new();
    let combos = combinations(collection, length - 1);
    for c in &combos {
        for &x in collection {
            let mut combo = Vec::with_capacity(length);
            combo.extend_from_slice(c);
            combo.push(x);
            result.push(combo);
        }
    }
    result
}

/// All combinations up to a certain length.
fn combos_upto<'a, T: ?Sized>(collection: &[&'a T], length: usize) -> Vec<Vec<&'a T>> {
    (0..=length)
        .map(|n| combinations(&collection, n))
        .flatten()
        .collect()
}

/// Attempt all instructions with a tree.
fn tree<'a>(instructions: &[&'a str]) -> HashSet<i32> {
    let mut reachable = HashSet::from([0]);
    let mut queue = VecDeque::from([0]);
    while let Some(x0) = queue.pop_front() {
        for inst in instructions {
            let x = apply(x0, inst);
            if x < 10_000 && reachable.insert(x) {
                queue.push_back(x);
            }
        }
    }
    reachable
}

const FP: &str = "05.txt";
fn main() {
    let input = read_to_string(FP).expect("unknown path");
    let instructions: Vec<&str> = input.split(" ").collect();

    let mut numbers: HashSet<i32> = HashSet::new();
    let combos = combos_upto(&instructions, 3);
    for inst in combos {
        numbers.insert(apply_many(0, &inst));
    }
    let sum: i32 = numbers.iter().sum();
    println!("PART 1: {sum}");
    let sum: i32 = tree(&instructions).iter().sum();
    println!("PART 2: {sum}");
}
