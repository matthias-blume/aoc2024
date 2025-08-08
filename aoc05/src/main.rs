// Advent-of-Code 2024
// Day 05
// Author: Matthias Blume

use std::cmp::Ordering::*;
use std::collections::HashSet;
use std::env;
use std::fs;

use util::iter::*;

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

    let mut forbidden: HashSet<(u64, u64)> = HashSet::new();

    let mut in_section1 = true;
    let mut good_total = 0;
    let mut bad_total = 0;

    for line in contents.lines() {
        if line.is_empty() {
            in_section1 = false;
            continue;
        }
        if in_section1 {
            match line.split('|').boxed()[..] {
                [x_str, y_str] => {
                    let x = x_str.parse().expect("left page number");
                    let y = y_str.parse().expect("right page number");
                    forbidden.insert((y, x));
                }
                _ => panic!("bad line in section one"),
            }
        } else {
            let mut pages: Vec<u64> = line
                .split(',')
                .map(|x| x.parse().expect("page number"))
                .collect();
            if pages
                .iter()
                .enumerate()
                .all(|(i, &page)| !(0..i).any(|j| forbidden.contains(&(pages[j], page))))
            {
                good_total += pages[pages.len() / 2];
            } else {
                pages.sort_by(|&a, &b| {
                    if a == b {
                        Equal
                    } else if forbidden.contains(&(a, b)) {
                        Greater
                    } else {
                        Less
                    }
                });
                bad_total += pages[pages.len() / 2];
            }
        }
    }

    println!("Part 1: {good_total}");
    println!("Part 1: {bad_total}");
}
