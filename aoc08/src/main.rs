// Advent-of-Code 2024
// Day 08
// Author: Matthias Blume

use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;

type Vector = (i64, i64);
type Loc = Vector;
type Dims = Vector;

type LocSet = HashSet<Loc>;
type Board = HashMap<char, LocSet>;

fn vector_between(x: Loc, y: Loc) -> Vector {
    (y.0 - x.0, y.1 - x.1)
}

fn add_vector(l: Loc, v: Vector) -> Loc {
    (l.0 + v.0, l.1 + v.1)
}

fn subtract_vector(l: Loc, v: Vector) -> Loc {
    (l.0 - v.0, l.1 - v.1)
}

fn loc_is_valid(l: Loc, d: Dims) -> bool {
    l.0 >= 0 && l.1 >= 0 && l.0 < d.0 && l.1 < d.1
}

fn gcd(mut x: i64, mut y: i64) -> i64 {
    if x < 0 {
        x = -x;
    }
    if y < 0 {
        y = -y;
    }
    if x < y {
        std::mem::swap(&mut x, &mut y);
    }
    while y > 0 {
        let z = x % y;
        x = y;
        y = z;
    }
    x
}

fn minimal_vector(v: Vector) -> Vector {
    if v.0 == 0 {
        (0, 1)
    } else if v.1 == 0 {
        (1, 0)
    } else {
        let d = gcd(v.0, v.1);
        (v.0 / d, v.1 / d)
    }
}

fn add_antinodes(x: Loc, y: Loc, d: Dims, nodes: &mut LocSet, part2: bool) {
    let v = vector_between(x, y);
    if part2 {
        let mv = minimal_vector(v);
        let mut z = x;
        while loc_is_valid(z, d) {
            nodes.insert(z);
            z = add_vector(z, mv);
        }
        z = subtract_vector(x, mv);
        while loc_is_valid(z, d) {
            nodes.insert(z);
            z = subtract_vector(z, mv);
        }
    } else {
        let a = add_vector(y, v);
        let b = subtract_vector(x, v);
        if loc_is_valid(a, d) {
            nodes.insert(a);
        }
        if loc_is_valid(b, d) {
            nodes.insert(b);
        }
    }
}

fn add_all_antinodes(locs: &LocSet, d: Dims, nodes: &mut LocSet, part2: bool) {
    for &x in locs {
        for &y in locs {
            if x != y {
                add_antinodes(x, y, d, nodes, part2);
            }
        }
    }
}

fn get_antinodes(board: &Board, d: Dims, part2: bool) -> LocSet {
    let mut nodes = HashSet::new();
    for locs in board.values() {
        add_all_antinodes(locs, d, &mut nodes, part2);
    }
    nodes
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

    let mut board = HashMap::new();
    let mut h = 0;
    let mut w = 0;
    for line in contents.lines() {
        w = 0;
        for c in line.chars() {
            if c.is_alphanumeric() {
                board.entry(c).or_insert_with(HashSet::new).insert((h, w));
            }
            w += 1
        }
        h += 1;
    }

    let d = (h, w);
    let part1_nodes = get_antinodes(&board, d, false);
    let part1_num_nodes = part1_nodes.len();
    println!("Part 1: {part1_num_nodes}");
    let part2_nodes = get_antinodes(&board, d, true);
    let part2_num_nodes = part2_nodes.len();
    println!("Part 2: {part2_num_nodes}");
}
