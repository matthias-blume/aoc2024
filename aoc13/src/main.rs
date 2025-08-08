// Advent-of-Code 2024
// Day 13
// Author: Matthias Blume

use std::env;
use std::fs;

use util::iter::*;

fn solve_linearly(dx: i64, dy: i64, x: i64, y: i64) -> i64 {
    if dx == 0 {
        if x == 0 {
            if dy == 0 || y % dy != 0 {
                0
            } else {
                y / dy
            }
        } else {
            0
        }
    } else if x % dx != 0 {
        0
    } else {
        let n = x / dx;
        if n * dy != y {
            0
        } else {
            n
        }
    }
}

fn solve(xa: i64, ya: i64, xb: i64, yb: i64, x: i64, y: i64) -> i64 {
    let d = xa * yb - xb * ya;
    if d == 0 {
        if 9 * (xb * xb + yb * yb) < xa * xa + ya * ya {
            solve_linearly(xb, yb, x, y)
        } else {
            3 * solve_linearly(xa, ya, x, y)
        }
    } else {
        let an = yb * x - xb * y;
        let bn = xa * y - ya * x;
        if an % d != 0 || bn % d != 0 {
            0
        } else {
            let a = an / d;
            let b = bn / d;
            3 * a + b
        }
    }
}

enum LineType {
    ButtonA,
    ButtonB,
    Prize,
    SectionEnd,
}
use LineType::*;

fn solve_all(contents: &str, offset: i64) -> i64 {
    let mut total = 0;
    let mut expected = ButtonA;
    let mut xa = 0;
    let mut ya = 0;
    let mut xb = 0;
    let mut yb = 0;
    for line in contents.lines() {
        match (expected, &line.split_whitespace().boxed()[..]) {
            (ButtonA, ["Button", "A:", dx, dy]) => {
                xa = dx[2..dx.len() - 1].parse().expect("X+?, (A)");
                ya = dy[2..].parse().expect("Y+? (A)");
                expected = ButtonB;
            }
            (ButtonB, ["Button", "B:", dx, dy]) => {
                xb = dx[2..dx.len() - 1].parse().expect("X+?, (B)");
                yb = dy[2..].parse().expect("Y+? (B)");
                expected = Prize;
            }
            (Prize, ["Prize:", px, py]) => {
                let x: i64 = px[2..px.len() - 1].parse().expect("X=?,");
                let y: i64 = py[2..].parse().expect("Y=?");
                total += solve(xa, ya, xb, yb, x + offset, y + offset);
                expected = SectionEnd;
            }
            (SectionEnd, []) => expected = ButtonA,
            _ => panic!("unexpected line: {}", line),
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

    let total_part1 = solve_all(&contents, 0);
    let total_part2 = solve_all(&contents, 10000000000000);

    println!("Part 1: {total_part1}");
    println!("Part 2: {total_part2}");
}
