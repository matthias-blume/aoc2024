// Advent-of-Code 2024
// Day 03
// Author: Matthias Blume

use std::env;
use std::fs;

#[derive(Debug)]
enum State {
    Start,
    M,
    MU,
    MUL,
    MULOpen,
    MULNum1 { x: i64 },
    MULComma { x: i64 },
    MULNum2 { x: i64, y: i64 },
    D,
    DO,
    DOOpen,
    DON,
    DONApostrophe,
    DONT,
    DONTOpen,
}

fn scan(line: &str, always: bool) -> i64 {
    let mut state = State::Start;
    let mut total = 0;
    let mut enabled = true;
    for c in line.chars() {
        match (c, &state) {
            ('m', State::Start) => state = State::M,
            ('u', State::M) => state = State::MU,
            ('l', State::MU) => state = State::MUL,
            ('(', State::MUL) => state = State::MULOpen,
            (c, State::MULOpen) if c.is_ascii_digit() => {
                state = State::MULNum1 {
                    x: c.to_digit(10).unwrap() as i64,
                }
            }
            (c, State::MULNum1 { x }) if c.is_ascii_digit() => {
                state = State::MULNum1 {
                    x: 10 * x + c.to_digit(10).unwrap() as i64,
                }
            }
            (',', &State::MULNum1 { x }) => state = State::MULComma { x },
            (c, &State::MULComma { x }) if c.is_ascii_digit() => {
                state = State::MULNum2 {
                    x,
                    y: c.to_digit(10).unwrap() as i64,
                }
            }
            (c, &State::MULNum2 { x, y }) if c.is_ascii_digit() => {
                state = State::MULNum2 {
                    x,
                    y: 10 * y + c.to_digit(10).unwrap() as i64,
                }
            }
            (')', State::MULNum2 { x, y }) => {
                if always || enabled {
                    total += x * y;
                }
                state = State::Start;
            }
            ('d', State::Start) => state = State::D,
            ('o', State::D) => state = State::DO,
            ('(', State::DO) => state = State::DOOpen,
            (')', State::DOOpen) => {
                enabled = true;
                state = State::Start;
            }
            ('n', State::DO) => state = State::DON,
            ('\'', State::DON) => state = State::DONApostrophe,
            ('t', State::DONApostrophe) => state = State::DONT,
            ('(', State::DONT) => state = State::DONTOpen,
            (')', State::DONTOpen) => {
                enabled = false;
                state = State::Start;
            }
            _ => state = State::Start,
        }
    }
    total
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

    let total_part1 = scan(&contents, true);
    let total_part2 = scan(&contents, false);

    println!("Part 1: total is {total_part1}");
    println!("Part 2: total is {total_part2}");
}
