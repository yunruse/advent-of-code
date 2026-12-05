#![allow(dead_code)]
use std::collections::HashSet;
use std::fs::read_to_string;
use std::hash::Hash;

/// Apply one instruction to a number.
fn apply(x: i32, instruction: &str) -> i32 {
    let instr = instruction.trim_prefix("[").trim_suffix("]");
    if instr == "oct" {
        format!("{x:o}").parse().unwrap()
    } else if instr == "bksp" {
        x / 10
    } else if instr.chars().nth(0) == Some('*') {
        let a: i32 = instr.trim_prefix("*").parse().unwrap();
        x * a
    } else if instr.chars().nth(0) == Some('/') {
        let a: i32 = instr.trim_prefix("/").parse().unwrap();
        x / a
    } else if instr.contains("->") {
        let (a, b) = instr.split_once("->").unwrap();
        format!("{x}").replace(a, b).parse().unwrap()
    } else {
        let a: i32 = instr.parse().unwrap();
        x * 10 + a
    }
}

fn apply_many(x0: i32, instrs: Vec<&str>) -> i32 {
    // print!("Applying to {x0}");
    let mut x: i32 = x0;
    for i in instrs {
        let x2 = apply(x, i);
        if x2 < 10_000 {
            x = x2;
        }
        // print!(" -> {i}: {x}");
    }
    // println!("");
    x
}

/// All combinations up to a certain length.
fn combinations<'a, T: ?Sized>(collection: &[&'a T], length: usize) -> Vec<Vec<&'a T>> {
    if length == 0 {
        vec![vec![]]
    } else {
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
}
fn combos_upto<'a, T: ?Sized>(collection: &[&'a T], length: usize) -> Vec<Vec<&'a T>> {
    let mut result = Vec::new();
    for i in 0..=length {
        result.extend(combinations(&collection, i))
    }
    result
}

fn setpop<T>(set: &mut HashSet<T>) -> Option<T>
where
    T: Hash + Clone + Eq,
{
    let el = set.iter().next()?.clone();
    set.remove(&el);
    Some(el)
}

/// Attempt all instructions with a tree.
fn tree<'a>(instructions: &[&'a str]) -> HashSet<i32> {
    let mut reachable: HashSet<i32> = HashSet::new();
    reachable.insert(0);
    let mut seen: HashSet<i32> = HashSet::new();
    let mut queue: HashSet<i32> = HashSet::new();
    queue.insert(0);

    while let Some(x0) = setpop(&mut queue) {
        seen.insert(x0);
        for inst in instructions {
            let x = apply(x0, inst);
            if x >= 10_000 {
                continue;
            }
            reachable.insert(x);
            if !seen.contains(&x) {
                queue.insert(x);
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
        numbers.insert(apply_many(0, inst));
    }
    let sum1: i32 = numbers.iter().sum();
    println!("PART 1: {sum1}");

    let sum2: i32 = tree(&instructions).iter().sum();
    println!("PART 2: {sum2}");
}
