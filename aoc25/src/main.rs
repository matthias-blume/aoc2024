// Advent-of-Code 2024
// Day 25
// Author: Matthias Blume

use std::env;
use std::fs;

#[derive(Copy, Clone)]
enum ReadState {
    New,
    Key,
    Lock,
}

fn fits(key: &[u32], lock: &[u32]) -> bool {
    for i in 0..5 {
	if key[i] + lock[i] > 6 {
	    return false
	}
    }
    true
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

    let mut locks = Vec::new();
    let mut keys = Vec::new();
    let mut cur = vec![0, 0, 0, 0, 0];
    let mut state = ReadState::New;

    for line in contents.lines() {
        match (state, line) {
            (ReadState::Key, "") => {
                keys.push(cur);
                cur = vec![0, 0, 0, 0, 0];
		state = ReadState::New;
            }
            (ReadState::Lock, "") => {
                locks.push(cur);
                cur = vec![0, 0, 0, 0, 0];
		state = ReadState::New;
            }
            (ReadState::New, "#####") => state = ReadState::Lock,
            (ReadState::New, ".....") => state = ReadState::Key,
            _ => {
                for (i, c) in line.chars().enumerate() {
                    if c == '#' {
                        cur[i] += 1;
                    }
                }
            }
        }
    }
    match state {
	ReadState::Key => keys.push(cur),
	ReadState::Lock => locks.push(cur),
	_ => (),
    }

    let mut pairs = 0;
    for key in keys.iter() {
	for lock in locks.iter() {
	    if fits(key, lock) {
		pairs += 1;
	    }
	}
    }

    println!("Number of key-lock pairs: {pairs}");
}
