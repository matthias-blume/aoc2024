// Advent-of-Code 2024
// Day 17
// Author: Matthias Blume
// Presentation

use std::env;
use std::fs;

use util::iter::*;

fn combo(x: usize, a: usize, b: usize, c: usize) -> usize {
    if x > 6 {
        panic!("{}: illegal combo operand", x);
    }
    match x {
        4 => a,
        5 => b,
        6 => c,
        _ => x,
    }
}

fn run(pgm: &[u8], mut a: usize, mut b: usize, mut c: usize) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut pc: usize = 0;
    let len = pgm.len();

    while pc < len {
        if pc == len - 1 {
            panic!("{}: trailing instruction", pgm[pc]);
        }
        let op = pgm[pc + 1] as usize;
        match pgm[pc] {
            0 => a >>= combo(op, a, b, c),
            1 => b ^= op,
            2 => b = combo(op, a, b, c) & 0x7,
            3 => {
                if a != 0 {
                    pc = op;
                    continue;
                }
            }
            4 => b ^= c,
            5 => out.push((combo(op, a, b, c) & 0x7) as u8),
            6 => b = a >> combo(op, a, b, c),
            7 => c = a >> combo(op, a, b, c),
            _ => panic!("{}: illegal instructon", pgm[pc]),
        }
        pc += 2;
    }
    out
}

fn find_a(pgm: &[u8], i: usize, a_so_far: u64) -> Option<u64> {
    if i == pgm.len() {
        return Some(a_so_far);
    }
    if i > pgm.len() {
        return None;
    }
    let rpos = pgm.len() - i - 1;
    for a_low_bits in 0..8 {
        // This is a direct implementation of the loop body of
        // the very specific program given in the AoC problem.
        let a_cand = (a_so_far << 3) | a_low_bits;
        let b = (a_cand & 7) ^ 1;
        let c = a_cand >> b;
        let b_out = (((b ^ c) ^ 4) & 7) as u8;
        let inst = pgm[rpos];
        if inst == b_out {
            if let Some(result) = find_a(pgm, i + 1, a_cand) {
                return Some(result);
            }
        }
    }
    None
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

    let mut a = 0;
    let mut b = 0;
    let mut c = 0;
    let mut pgm: Vec<u8> = Vec::new();

    for line in contents.lines() {
        match line.split_whitespace().boxed()[..] {
            ["Register", "A:", v] => a = v.parse().expect("Register A"),
            ["Register", "B:", v] => b = v.parse().expect("Register B"),
            ["Register", "C:", v] => c = v.parse().expect("Register C"),
            [] => (),
            ["Program:", ops] => {
                pgm = ops.split(",").map(|v| v.parse().expect("opcode")).collect();
            }
            _ => panic!("bad input line: {}", line),
        }
    }

    if let Some(arg) = args.next() {
        a = arg.parse().expect("Initial A")
    }

    let out = run(&pgm, a, b, c);

    let out_str = out
        .iter()
        .map(|x| x.to_string())
        .collect::<Vec<String>>()
        .join(",");

    println!("Part 1: {out_str}");

    if let Some(a_min) = find_a(&pgm, 0, 0) {
        println!("Part 2: found {a_min}");
    } else {
        println!("Part 2: not found");
    }
}
