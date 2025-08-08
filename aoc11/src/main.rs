// Advent-of-Code 2024
// Day 11
// Author: Matthias Blume

use std::env;
use std::fs;
use std::collections::HashMap;

type Memo = HashMap<(u64, usize), usize>;

fn try_split_even(x: u64) -> Option<(u64, u64)> {
    let mut modulus = 1;
    while x >= modulus * modulus {
        modulus *= 10;
    }
    if 10 * x < modulus * modulus {
        None
    } else {
        Some((x / modulus, x % modulus))
    }
}

fn count_splits(x: u64, blinks: usize, memo: &mut Memo) -> usize {
    if blinks == 0 {
        return 1;
    }
    if x == 0 {
        count_splits_m(1, blinks - 1, memo)
    } else if let Some((h, l)) = try_split_even(x) {
        count_splits_m(h, blinks - 1, memo) + count_splits_m(l, blinks - 1, memo)
    } else {
        count_splits_m(x * 2024, blinks - 1, memo)
    }
}

fn count_splits_m(x: u64, blinks: usize, memo: &mut Memo) -> usize {
    if let Some(&c) = memo.get(&(x, blinks)) {
	c
    } else {
	let c = count_splits(x, blinks, memo);
	memo.insert((x, blinks), c);
	c
    }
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
    let blinks = match args.next() {
        Some(arg) => arg.parse().expect("blinks"),
        _ => panic!("{}: no blinks", program),
    };

    let contents = fs::read_to_string(file_path).expect("Could not read file");

    let mut memo = HashMap::new();

    let count: usize = contents
        .split_whitespace()
        .map(|x| count_splits_m(x.parse().expect("stone"), blinks, &mut memo))
        .sum();

    println!("Part 1: {count}");
}
