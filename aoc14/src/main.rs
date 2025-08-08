// Advent-of-Code 2024
// Day 14
// Author: Matthias Blume

use std::cmp::Ordering;
use std::cmp::Ordering::*;
use std::collections::HashSet;
use std::env;
use std::fs;

use util::iter::*;

fn evolve(p: i64, v: i64, bound: i64, seconds: i64) -> i64 {
    (p + seconds * v).rem_euclid(bound)
}

fn evolved_half(p: i64, v: i64, bound: i64, seconds: i64) -> Ordering {
    evolve(p, v, bound, seconds).cmp(&(bound / 2))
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

    let mut seconds: i64 = 100;
    let mut height: i64 = 103;
    let mut width: i64 = 101;

    if let Some(sec) = args.next() {
        seconds = sec.parse().expect("seconds");
    }
    if let Some(w) = args.next() {
        width = w.parse().expect("width");
    }
    if let Some(h) = args.next() {
        height = h.parse().expect("height");
    }

    let contents = fs::read_to_string(file_path).expect("Could not read file");

    let mut start: Vec<(i64, i64)> = Vec::new();
    let mut velocity: Vec<(i64, i64)> = Vec::new();

    for line in contents.lines() {
        match line.split_whitespace().boxed()[..] {
            [p, v] => {
                match p[2..].split(",").boxed()[..] {
                    [pxs, pys] => start.push((
                        pxs.parse().expect("x position"),
                        pys.parse().expect("y position"),
                    )),
                    _ => panic!("bad position spec"),
                }
                match v[2..].split(",").boxed()[..] {
                    [vxs, vys] => velocity.push((
                        vxs.parse().expect("x velocity"),
                        vys.parse().expect("y velocity"),
                    )),
                    _ => panic!("bad velocity spec"),
                }
            }
            _ => panic!("ill-formed line"),
        }
    }

    let mut ul = 0;
    let mut ur = 0;
    let mut ll = 0;
    let mut lr = 0;

    for (i, &(px, py)) in start.iter().enumerate() {
        let (vx, vy) = velocity[i];
        match (
            evolved_half(px, vx, width, seconds),
            evolved_half(py, vy, height, seconds),
        ) {
            (Less, Less) => ul += 1,
            (Less, Greater) => ur += 1,
            (Greater, Less) => ll += 1,
            (Greater, Greater) => lr += 1,
            _ => (),
        }
    }

    let part1_total = ul * ur * ll * lr;
    println!("Part 1: {part1_total}");

    let mut s = 0;
    'outer: while s < 100000000 {
        s += 1;
        let mut positions: HashSet<(i64, i64)> = HashSet::new();
        for (i, &(px, py)) in start.iter().enumerate() {
            let (vx, vy) = velocity[i];
            let p = (evolve(px, vx, width, s), evolve(py, vy, height, s));
            if !positions.insert(p) {
                continue 'outer;
            }
        }
        println!("Part 2 candidate: {s}");
    }
}
