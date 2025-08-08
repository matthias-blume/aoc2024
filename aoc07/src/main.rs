// Advent-of-Code 2024
// Day 07
// Author: Matthias Blume

use std::env;
use std::fs;

use util::iter::*;

fn dec_factor(mut x: u64) -> u64 {
    let mut f = 1;
    while x > 0 {
        f *= 10;
        x /= 10;
    }
    f
}

fn ends_with(x: u64, y: u64) -> bool {
    let f = dec_factor(y);
    x % f == y
}

fn without(x: u64, y: u64) -> u64 {
    x / dec_factor(y)
}

fn is_solvable(operands: &[u64], goal: u64, part2: bool) -> bool {
    let n = operands.len();
    if n == 0 {
        false
    } else if n == 1 {
        goal == operands[0]
    } else {
        let last = operands[n - 1];
        (goal % last == 0 && is_solvable(&operands[0..n - 1], goal / last, part2))
            || (goal >= last && is_solvable(&operands[0..n - 1], goal - last, part2))
            || (part2
                && ends_with(goal, last)
                && is_solvable(&operands[0..n - 1], without(goal, last), part2))
    }
}

fn solve_line(line: &str, part2: bool) -> u64 {
    match line.split(":").boxed()[..] {
        [gstr, ops] => {
            let goal = gstr.parse().expect("goal");
            let operands = ops
                .split_whitespace()
                .map(|x| x.parse().expect("operand"))
                .collect::<Vec<_>>();
            if is_solvable(&operands, goal, part2) {
                goal
            } else {
                0
            }
        }
        _ => panic!("Bad input line: {}", line),
    }
}

fn solve_line_part1(line: &str) -> u64 {
    solve_line(line, false)
}

fn solve_line_part2(line: &str) -> u64 {
    solve_line(line, true)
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

    let part1: u64 = contents.lines().map(solve_line_part1).sum();
    let part2: u64 = contents.lines().map(solve_line_part2).sum();

    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}
