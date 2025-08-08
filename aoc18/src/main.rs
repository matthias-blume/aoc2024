// Advent-of-Code 2024
// Day 18
// Author: Matthias Blume

use pathfinding::directed::dijkstra::dijkstra;
use std::env;
use std::fs;
use std::collections::HashSet;

use util::iter::*;

type Pos = (usize, usize);

fn successors(corrupted: &HashSet<Pos>, (h, w): Pos, (i, j): Pos) -> Vec<(Pos, usize)> {
    let mut v = Vec::new();
    if i > 0 && !corrupted.contains(&(i-1, j)) {
	v.push(((i-1, j), 1));
    }
    if i < h - 1 && !corrupted.contains(&(i+1, j)) {
	v.push(((i+1, j), 1));
    }
    if j > 0 && !corrupted.contains(&(i, j-1)) {
	v.push(((i, j-1), 1));
    }
    if j < w - 1 && !corrupted.contains(&(i, j+1)) {
	v.push(((i, j+1), 1));
    }
    v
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
    let height: usize = match args.next() {
	Some(arg) => arg.parse().expect("height"),
	_ => panic!("{}: no height", program),
    };
    let width: usize = match args.next() {
	Some(arg) => arg.parse().expect("width"),
	_ => panic!("{}: no width", program),
    };
    let dims = (height, width);
    let goal = (height - 1, width - 1);
    let mut limit: usize = 1000000000;
    if let Some(arg) = args.next() {
	limit = arg.parse().expect("limit");
    };

    let contents = fs::read_to_string(file_path).expect("Could not read file");

    let mut corrupted = HashSet::new();
    let mut n = 0;
    for line in contents.lines() {
	n += 1;
	let (y, x) =
	    match line.split(",").boxed()[..] {
		[xs, ys] => (ys.parse().expect("y"), xs.parse().expect("x")),
		_ => panic!("bad input line: {}", line),
	    };
	corrupted.insert((y, x));
	if n >= limit {
	    let d = dijkstra(
		&(0, 0),
		|&p| successors(&corrupted, dims, p).into_iter(),
		|&p| p == goal);
	    if n == limit {
		if let Some((_, cost)) = d {
		    println!("Part 1: {cost}");
		} else {
		    println!("Part 1: no path");
		}
	    } else if d.is_none() {
		println!("Part 2: {x},{y}");
		return;
	    }
	}
    }
}
