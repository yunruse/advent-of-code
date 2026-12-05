use std::collections::{HashSet, VecDeque};
use std::fs::read_to_string;
use std::str::FromStr;

#[derive(Debug)]
enum Instruction {
    Oct(),
    Backspace(),
    Append(i32),
    Mult(i32),
    Div(i32),
    Replace(char, char),
}

// MARK: Instruction parsing

#[derive(Debug, PartialEq, Eq)]
struct InstructionParseError;

impl From<std::num::ParseIntError> for InstructionParseError {
    fn from(error: std::num::ParseIntError) -> Self {
        InstructionParseError
    }
}
fn _first_char(string: &str) -> Result<char, InstructionParseError> {
    if string.len() != 1 {
        Err(InstructionParseError)
    } else {
        Ok(string.chars().nth(0).unwrap())
    }
}
impl FromStr for Instruction {
    type Err = InstructionParseError;
    fn from_str(instruction: &str) -> Result<Self, Self::Err> {
        let instr = instruction.trim_prefix("[").trim_suffix("]");
        if instr == "oct" {
            Ok(Self::Oct())
        } else if instr == "bksp" {
            Ok(Self::Backspace())
        } else if let Some(a0) = instr.strip_prefix('*') {
            Ok(Self::Mult(a0.parse()?))
        } else if let Some(a0) = instr.strip_prefix('/') {
            Ok(Self::Div(a0.parse()?))
        } else if let Some((a, b)) = instr.split_once("->") {
            Ok(Self::Replace(_first_char(a)?, _first_char(b)?))
        } else {
            Ok(Self::Append(instr.parse()?))
        }
    }
}

// MARK: Instruction application
impl Instruction {
    fn apply(&self, x: i32) -> i32 {
        match self {
            Self::Oct() => format!("{x:o}").parse().unwrap(),
            Self::Backspace() => x / 10,
            Self::Append(a) => x * 10 + a,
            Self::Mult(a) => x * a,
            Self::Div(a) => x / a,
            Self::Replace(a, b) => x
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
        }
    }
    /// Apply function but within 4 digits.
    fn apply_limiting(&self, x: i32) -> i32 {
        let x2 = self.apply(x);
        if x2 < 10_000 {
            x2
        } else {
            x
        }
    }
}
fn apply_many(x0: i32, instrs: &[&Instruction]) -> i32 {
    instrs.iter().fold(x0, |x, i| i.apply_limiting(x))
}

// MARK: Combinatorics

/// All combinations of a certain length.
fn combinations<T>(collection: &[T], length: usize) -> Vec<Vec<&T>> {
    if length == 0 {
        return vec![vec![]];
    }
    let mut result = Vec::new();
    let combos = combinations(&collection, length - 1);
    for c in &combos {
        for x in collection {
            let mut combo = Vec::with_capacity(length);
            combo.extend(c);
            combo.push(x);
            result.push(combo);
        }
    }
    result
}

/// All combinations up to a certain length.
fn combos_upto<T>(collection: &[T], length: usize) -> Vec<Vec<&T>> {
    (0..=length)
        .map(|n| combinations(&collection, n))
        .flatten()
        .collect()
}

/// Attempt all instructions with a tree.
fn tree(instructions: &[Instruction]) -> HashSet<i32> {
    let mut reachable = HashSet::from([0]);
    let mut queue = VecDeque::from([0]);
    while let Some(x0) = queue.pop_front() {
        for inst in instructions {
            let x = inst.apply(x0);
            if x < 10_000 && reachable.insert(x) {
                queue.push_back(x);
            }
        }
    }
    reachable
}

// MARK: Main

const FP: &str = "05.txt";
fn main() {
    let instructions: Vec<Instruction> = read_to_string(FP)
        .expect("unknown path")
        .split(" ")
        .map(|x| Instruction::from_str(x).unwrap())
        .collect();
    println!("{instructions:?}");
    // return ();

    let mut numbers: HashSet<i32> = HashSet::new();
    let combos = combos_upto(&instructions, 3);
    for instrset in combos {
        numbers.insert(apply_many(0, &instrset));
    }
    let sum: i32 = numbers.iter().sum();
    println!("PART 1: {sum}");
    let sum: i32 = tree(&instructions).iter().sum();
    println!("PART 2: {sum}");
}
