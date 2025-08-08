// Advent-of-Code 2024
// Day 12
// Author: Matthias Blume

use std::collections::HashMap;
use std::env;
use std::fs;
use union_find::{QuickFindUf, UnionByRank, UnionFind};

type Uf = QuickFindUf<UnionByRank>;

type Line = Vec<char>;
struct Area {
    lines: Vec<Line>,
    width: usize,
    height: usize,
    sz: usize,
    uf: Uf,
}

fn is_corner(same_left: bool, same_right: bool, same_diag: bool) -> bool {
    (!same_left && !same_right) || (same_left && same_right && !same_diag)
}

impl Area {
    fn get_char(&self, i: usize, j: usize) -> char {
        if i == self.height || j == self.width {
            '*'
        } else {
            self.lines[i][j]
        }
    }

    fn left_char(&self, i: usize, j: usize) -> char {
        if j == 0 {
            '*'
        } else {
            self.get_char(i, j - 1)
        }
    }

    fn up_char(&self, i: usize, j: usize) -> char {
        if i == 0 {
            '*'
        } else {
            self.get_char(i - 1, j)
        }
    }

    fn index(&self, i: usize, j: usize) -> usize {
        i * self.width + j
    }

    fn find(&mut self, i: usize, j: usize) -> usize {
        if i == self.height || j == self.width {
            self.sz
        } else {
            self.uf.find(self.index(i, j))
        }
    }

    fn find_left(&mut self, i: usize, j: usize) -> usize {
        if j == 0 {
            self.sz
        } else {
            self.find(i, j - 1)
        }
    }

    fn find_up(&mut self, i: usize, j: usize) -> usize {
        if i == 0 {
            self.sz
        } else {
            self.find(i - 1, j)
        }
    }

    fn find_up_left(&mut self, i: usize, j: usize) -> usize {
        if i == 0 || j == 0 {
            self.sz
        } else {
            self.find(i - 1, j - 1)
        }
    }

    fn union_left(&mut self, i: usize, j: usize) {
        let idx = self.index(i, j);
        self.uf.union(idx, idx - 1);
    }

    fn union_up(&mut self, i: usize, j: usize) {
        let idx = self.index(i, j);
        self.uf.union(idx, idx - self.width);
    }

    fn corner_sets(&mut self, i: usize, j: usize) -> (usize, usize, usize, usize) {
        (
            self.find_up_left(i, j),
            self.find_up(i, j),
            self.find_left(i, j),
            self.find(i, j),
        )
    }

    fn corners(&mut self, ul: usize, ur: usize, ll: usize, lr: usize) -> (bool, bool, bool, bool) {
        (
            is_corner(ul == ur, ul == ll, ul == lr),
            is_corner(ur == lr, ur == ul, ur == ll),
            is_corner(ll == ul, ll == lr, ll == ur),
            is_corner(lr == ur, lr == ll, lr == ul),
        )
    }
}

fn calculate(area: &mut Area) -> (usize, usize) {
    for i in 0..area.height {
        for j in 0..area.width {
            if area.get_char(i, j) == area.left_char(i, j) {
                area.union_left(i, j);
            }
            if area.get_char(i, j) == area.up_char(i, j) {
                area.union_up(i, j);
            }
        }
    }

    let mut areas: HashMap<usize, usize> = HashMap::new();
    let mut circumferences: HashMap<usize, usize> = HashMap::new();

    for i in 0..area.height {
        for j in 0..area.width {
            let s = area.find(i, j);
            *areas.entry(s).or_insert(0) += 1;
            let nc1 = if s == area.find_left(i, j) { 0 } else { 2 };
            let nc2 = if s == area.find_up(i, j) { 0 } else { 2 };
            *circumferences.entry(s).or_insert(0) += nc1 + nc2;
        }
    }

    let mut corners: HashMap<usize, usize> = HashMap::new();
    for i in 0..area.height + 1 {
        for j in 0..area.width + 1 {
            let (ul, ur, ll, lr) = area.corner_sets(i, j);
            let (ulc, urc, llc, lrc) = area.corners(ul, ur, ll, lr);
            if ulc {
                *corners.entry(ul).or_insert(0) += 1;
            }
            if urc {
                *corners.entry(ur).or_insert(0) += 1;
            }
            if llc {
                *corners.entry(ll).or_insert(0) += 1;
            }
            if lrc {
                *corners.entry(lr).or_insert(0) += 1;
            }
        }
    }

    let mut total_part1 = 0;
    let mut total_part2 = 0;
    for (s, area) in areas {
        total_part1 += area * circumferences.get(&s).expect("circumference");
        total_part2 += area * corners.get(&s).expect("corner");
    }
    (total_part1, total_part2)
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

    let lines: Vec<Vec<_>> = contents
        .lines()
        .map(|line| line.chars().collect())
        .collect();
    let height = lines.len();
    let width = lines[0].len();
    let sz = height * width;
    let mut area = Area {
        lines,
        height,
        width,
        sz,
        uf: Uf::new(sz),
    };

    let (cost_part1, cost_part2) = calculate(&mut area);

    println!("Part 1: {cost_part1}");
    println!("Part 2: {cost_part2}");
}
