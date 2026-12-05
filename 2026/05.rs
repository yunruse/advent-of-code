use std::collections::VecDeque;
use std::fs::read_to_string;
use std::str::FromStr;

#[derive(Debug)]
enum Instruction {
    Oct(),
    Backspace(),
    Append(usize),
    Mult(usize),
    Div(usize),
    Replace(char, char),
}

// MARK: Instruction parsing

#[derive(Debug, PartialEq, Eq)]
struct InstructionParseError;

impl From<std::num::ParseIntError> for InstructionParseError {
    fn from(_: std::num::ParseIntError) -> Self {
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
    fn apply(&self, x: usize) -> usize {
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
    fn apply_limiting(&self, x: usize) -> usize {
        let x2 = self.apply(x);
        if x2 < 10_000 {
            x2
        } else {
            x
        }
    }
}

// MARK: Tree spanning

/// Attempt to a certain layer any instruction combo up to a limit.
fn tree_lim(instructions: &[Instruction], n: usize) -> Vec<bool> {
    let mut seen = vec![false; 10_000];
    seen[0] = true;
    let mut queue = vec![0];
    for _ in 0..n {
        let mut next_queue = Vec::new();
        for &x0 in &queue {
            for inst in instructions {
                let x = inst.apply_limiting(x0);
                if !seen[x] {
                    seen[x] = true;
                    next_queue.push(x);
                }
            }
        }
        queue = next_queue;
    }
    seen
}

/// Attempt all instructions with a tree.
fn tree(instructions: &[Instruction]) -> Vec<bool> {
    let mut seen = vec![false; 10_000];
    seen[0] = true;
    let mut queue = VecDeque::from([0]);
    while let Some(x0) = queue.pop_front() {
        for inst in instructions {
            let x = inst.apply_limiting(x0);
            if !seen[x] {
                seen[x] = true;
                queue.push_back(x);
            }
        }
    }
    seen
}

fn sum_indices(seen: &Vec<bool>) -> usize {
    seen.iter()
        .enumerate()
        .filter_map(|(n, &s)| s.then_some(n))
        .sum()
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

    let sum: usize = sum_indices(&tree_lim(&instructions, 3));
    println!("PART 1: {sum}");
    let sum: usize = sum_indices(&tree(&instructions));
    println!("PART 2: {sum}");
}
