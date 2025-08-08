// Advent-of-Code 2024
// Day 19
// Author: Matthias Blume

use std::env;
use std::fs;

type Pattern = [u8];

trait LinVec<T> {
    fn lin_push(self, x: T) -> Self;
}

impl<T> LinVec<T> for Vec<T> {
    fn lin_push(mut self, x: T) -> Self {
        self.push(x);
        self
    }
}

fn count(goal: &Pattern, patterns: &[&Pattern]) -> u64 {
    let n = goal.len();
    (0..n).rev().fold(vec![1], |counts, i| {
        let s = patterns
            .iter()
            .filter(|p| goal[i..].starts_with(p))
            .map(|p| counts[n - i - p.len()])
            .sum();
        counts.lin_push(s)
    })[n]
}

fn main() {
    let mut args = env::args();
    let program = match args.next() {
        Some(arg) => arg,
        _ => panic!("no program name"),
    };
    let file_path = match args.next() {
        Some(arg) => arg,
        _ => panic!("{}: no input file name", program),
    };

    let contents = fs::read_to_string(file_path).expect("Could not read file");

    let mut patterns: Vec<&Pattern> = Vec::new();
    let mut solving = false;
    let mut num_possible = 0;
    let mut total = 0;
    for line in contents.lines() {
        if line.is_empty() {
            solving = true;
            continue;
        }
        if !solving {
            for p in line.split_whitespace().map(|s| s.as_bytes()) {
                let l = p.len();
                if l > 0 && p[l - 1] == b',' {
                    patterns.push(&p[0..l - 1]);
                } else {
                    patterns.push(p)
                }
            }
        } else {
            let goal = line.as_bytes();
            let c = count(goal, &patterns);
            total += c;
            if c > 0 {
                num_possible += 1;
            }
        }
    }

    println!("Part 1: {num_possible}");
    println!("Part 2: {total}");
}
