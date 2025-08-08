// Advent-of-Code 2024
// Day 04
// Author: Matthias Blume

use std::env;
use std::fs;

enum Direction {
    E,
    S,
    SE,
    SW,
}

fn check_xmas(input: &[&[u8]], i: usize, j: usize, d: Direction) -> bool {
    let c1 = input[i][j];
    let (c2, c3, c4) = match d {
        Direction::E => (input[i][j + 1], input[i][j + 2], input[i][j + 3]),
        Direction::S => (input[i + 1][j], input[i + 2][j], input[i + 3][j]),
        Direction::SE => (
            input[i + 1][j + 1],
            input[i + 2][j + 2],
            input[i + 3][j + 3],
        ),
        Direction::SW => (
            input[i + 1][j - 1],
            input[i + 2][j - 2],
            input[i + 3][j - 3],
        ),
    };
    (c1 == b'X' && c2 == b'M' && c3 == b'A' && c4 == b'S')
        || (c1 == b'S' && c2 == b'A' && c3 == b'M' && c4 == b'X')
}

fn count_xmas(input: &[&[u8]]) -> u64 {
    let h = input.len();
    if h == 0 {
        return 0;
    }
    let w = input[0].len();
    let mut count = 0;
    for i in 0..h {
        for j in 0..w {
            if j < w - 3 {
                if check_xmas(input, i, j, Direction::E) {
                    count += 1;
                }
                if i < h - 3 && check_xmas(input, i, j, Direction::SE) {
                    count += 1;
                }
            }
            if i < h - 3 {
                if check_xmas(input, i, j, Direction::S) {
                    count += 1;
                }
                if j >= 3 && check_xmas(input, i, j, Direction::SW) {
                    count += 1
                }
            }
        }
    }
    count
}

fn check_x_mas(input: &[&[u8]], i: usize, j: usize) -> bool {
    input[i + 1][j + 1] == b'A'
        && ((input[i][j] == b'M' && input[i + 2][j + 2] == b'S')
            || (input[i][j] == b'S' && input[i + 2][j + 2] == b'M'))
        && ((input[i][j + 2] == b'M' && input[i + 2][j] == b'S')
            || (input[i][j + 2] == b'S' && input[i + 2][j] == b'M'))
}

fn count_x_mas(input: &[&[u8]]) -> u64 {
    let h = input.len();
    if h == 0 {
        return 0;
    }
    let w = input[0].len();
    let mut count = 0;
    for i in 0..h - 2 {
        for j in 0..w - 2 {
            if check_x_mas(input, i, j) {
                count += 1;
            }
        }
    }
    count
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

    let board = contents.lines().map(|l| l.as_bytes()).collect::<Vec<_>>();

    let xmas = count_xmas(&board);

    println!("Part 1: {xmas}");

    let x_mas = count_x_mas(&board);

    println!("Part 2: {x_mas}");
}
