// Advent-of-Code 2024
// Day 01
// Author: Matthias Blume

use std::collections::HashMap;
use std::env;
use std::fs;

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

    let mut left: Vec<i64> = Vec::new();
    let mut right = Vec::new();
    let mut rightcounts = HashMap::new();

    for line in contents.lines() {
        match line.split_whitespace().collect::<Box<[_]>>()[..] {
            [l, r] => {
                let lv = l.parse().expect("Left value");
                let rv = r.parse().expect("Right value");
                left.push(lv);
                right.push(rv);
                rightcounts.entry(rv).and_modify(|c| *c += 1).or_insert(1);
            }
            _ => panic!("Invalid input line: {}", line),
        }
    }
    left.sort();
    right.sort();
    let diffsum: i64 = left
        .iter()
        .zip(right.iter())
        .map(|(l, r)| (l - r).abs())
        .sum();
    println!("Part 1: diff sum: {diffsum}");
    let simscore: i64 = left
        .iter()
        .map(|l| l * rightcounts.get(l).unwrap_or(&0))
        .sum();
    println!("Part 2: sim score: {simscore}");
}
