// Advent-of-Code 2024
// Day 22
// Author: Matthias Blume

use std::env;
use std::fs;
use std::collections::{HashMap,HashSet};

const PRUNE: u64 = 0xffffff;

type Quad = (i64, i64, i64, i64);
type CostMap = HashMap<Quad, i64>;

fn next_secret(s: u64) -> u64 {
    let s1 = ((s << 6) ^ s) & PRUNE;
    let s2 = ((s1 >> 5) ^ s1) & PRUNE;
    ((s2 << 11) ^ s2) & PRUNE
}

fn nth_secret(mut s: u64, mut n: u64) -> u64 {
    while n > 0 {
	s = next_secret(s);
	n -= 1;
    }
    s
}

fn record_rewards(s0: u64, mut n: u64, rewards: &mut CostMap) {
    let mut seen = HashSet::new();
    let p0 = (s0 % 10) as i64;
    let s1 = next_secret(s0);
    let p1 = (s1 % 10) as i64;
    let mut d1 = p1 - p0;
    let s2 = next_secret(s1);
    let p2 = (s2 % 10) as i64;
    let mut d2 = p2 - p1;
    let mut s3 = next_secret(s2);
    let mut p3 = (s3 % 10) as i64;
    let mut d3 = p3 - p2;
    n -= 3;
    while n > 0 {
	n -= 1;
	let s4 = next_secret(s3);
	let p4 = (s4 % 10) as i64;
	let d4 = p4 - p3;
	let t = (d1, d2, d3, d4);
	if seen.insert(t) {
	    *rewards.entry(t).or_insert(0) += p4;
	}
	d1 = d2;
	d2 = d3;
	(s3, p3, d3) = (s4, p4, d4);
    }
}

fn max_reward(rewards: &CostMap) -> i64 {
    *rewards.values().max().expect("max")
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

    let mut total = 0;
    let mut rewards: CostMap = HashMap::new();
    for line in contents.lines() {
	let n: u64 = line.parse().expect("number");
	let n2000 = nth_secret(n, 2000);
	total += n2000;
	record_rewards(n, 2000, &mut rewards);
    }
    println!("Part 1: {total}");

    let mx = max_reward(&rewards);
    println!("Part 2: {mx}");
    
}
