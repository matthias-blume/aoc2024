// Advent-of-Code 2024
// Day 02
// Author: Matthias Blume

use std::env;
use std::fs;

fn is_safe(levels: &[i64]) -> bool {
    let len = levels.len();
    if len < 2 {
        return true;
    }
    let asc = levels[0] < levels[1];
    let mut x = levels[0];
    for &y in levels.iter().skip(1) {
        if asc {
            if y < x + 1 || y > x + 3 {
                return false;
            }
        } else if x < y + 1 || x > y + 3 {
            return false;
        }
        x = y;
    }
    true
}

fn is_safe_dampened(levels: &[i64]) -> bool {
    if is_safe(levels) {
        return true;
    }
    for i in 0..levels.len() {
        let shortened = levels
            .iter()
            .enumerate()
            .filter_map(|(j, x)| if j == i { None } else { Some(*x) })
            .collect::<Vec<_>>();
        if is_safe(&shortened) {
            return true;
        }
    }
    false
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

    let mut safe_count: i64 = 0;
    let mut dampened_safe_count: i64 = 0;
    for line in contents.lines() {
        let levels = line
            .split_whitespace()
            .map(|x| x.parse().expect("level"))
            .collect::<Vec<_>>();
        if is_safe(&levels) {
            safe_count += 1;
        }
        if is_safe_dampened(&levels) {
            dampened_safe_count += 1;
        }
    }

    println!("Part 1: safe count = {safe_count}");
    println!("Part 2: dampened safe count = {dampened_safe_count}");
}
