// Advent-of-Code 2024
// Day 09
// Author: Matthias Blume

use std::env;
use std::fs;

#[derive(Clone, Copy)]
struct File {
    id: usize,
    start: usize,
    len: usize,
}

struct Gap {
    start: usize,
    len: usize,
}

fn file_checksum(b: &File) -> usize {
    b.id * ((b.len * (b.start + b.start + b.len - 1)) / 2)
}

fn compact_checksum(files: &[File]) -> usize {
    if files.is_empty() {
        return 0;
    }

    let mut checksum = 0;

    let mut cur = 0;
    let mut f = 0; // index first file
    let mut l = files.len() - 1; // index last file
    let mut last = files[l];

    while f < l {
        let gap = files[f].start - cur;
        if gap == 0 {
            checksum += file_checksum(&files[f]);
            cur = files[f].start + files[f].len;
            f += 1;
        } else if last.len <= gap {
            checksum += file_checksum(&File {
                id: last.id,
                start: cur,
                len: last.len,
            });
            cur += last.len;
            l -= 1;
            last = files[l];
        } else {
            checksum += file_checksum(&File {
                id: last.id,
                start: cur,
                len: gap,
            });
            last.len -= gap;
            cur = files[f].start;
        }
    }

    checksum += file_checksum(&File {
        id: last.id,
        start: cur,
        len: last.len,
    });
    checksum
}

fn find_gap(len: usize, gaps: &[Gap]) -> Option<usize> {
    for (i, gap) in gaps.iter().enumerate() {
        if gap.len >= len {
            return Some(i);
        }
    }
    None
}

fn nofrag_checksum(files: &[File], mut gaps: Vec<Gap>) -> usize {
    let mut checksum = file_checksum(&files[0]);
    for i in 0..files.len() - 1 {
        let f = files.len() - i - 1;
        let file = &files[f];
        let len = file.len;
        if let Some(g) = find_gap(len, &gaps[0..f]) {
            checksum += file_checksum(&File {
                id: file.id,
                start: gaps[g].start,
                len,
            });
            gaps[g].start += len;
            gaps[g].len -= len;
        } else {
            checksum += file_checksum(file);
        }
    }
    checksum
}

fn construct_files_and_gaps(spec: &[usize]) -> (Vec<File>, Vec<Gap>) {
    if spec.is_empty() {
        panic!("Empty spec!");
    }
    let mut files = Vec::new();
    let mut gaps = Vec::new();
    files.push(File {
        id: 0,
        start: 0,
        len: spec[0],
    });
    let mut id = 1;
    let mut start = spec[0];
    while 2 * id < spec.len() {
        let gap = spec[2 * id - 1];
        gaps.push(Gap { start, len: gap });
        start += gap;
        let len = spec[2 * id];
        files.push(File { id, start, len });
        start += len;
        id += 1;
    }
    (files, gaps)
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

    let spec: Vec<usize> = contents
        .chars()
        .filter(|c| c.is_ascii_digit())
        .map(|c| c.to_digit(10).expect("digit") as usize)
        .collect();

    let (files, gaps) = construct_files_and_gaps(&spec);

    let checksum_part1 = compact_checksum(&files);
    println!("Part 1: {checksum_part1}");

    let checksum_part2 = nofrag_checksum(&files, gaps);
    println!("Part 2: {checksum_part2}");
}
