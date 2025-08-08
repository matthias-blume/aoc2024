// Advent-of-Code 2024
// Day 20
// Author: Matthias Blume

use pathfinding::directed::dijkstra::dijkstra_all;
use std::collections::HashMap;
use std::env;
use std::fs;

use util::iter::*;

type Pos = (i64, i64);

type CostMap = HashMap<Pos, (Pos, usize)>;

fn east(p: Pos) -> Pos {
    (p.0, p.1 + 1)
}

fn west(p: Pos) -> Pos {
    (p.0, p.1 - 1)
}

fn north(p: Pos) -> Pos {
    (p.0 - 1, p.1)
}

fn south(p: Pos) -> Pos {
    (p.0 + 1, p.1)
}

fn is_free(board: &[Vec<bool>], p: Pos) -> bool {
    let i = p.0;
    let j = p.1;
    if i < 0 || j < 0 {
        return false;
    }
    let ui = i as usize;
    let uj = j as usize;
    if ui >= board.len() || uj >= board[ui].len() {
        return false;
    }
    !board[i as usize][j as usize]
}

fn board_successors(board: &[Vec<bool>], p: Pos) -> Vec<(Pos, usize)> {
    [north(p), south(p), east(p), west(p)]
        .into_iter()
        .filter(|&np| is_free(board, np))
        .map(|np| (np, 1))
        .collect()
}

fn cheat_successors(board: &[Vec<bool>], p: Pos, steps: i64) -> Vec<(Pos, usize)> {
    let mut v = Vec::new();
    for i in 1..steps + 1 {
        for j in 1..steps + 1 - i {
            let s = i + j;
            let p1 = (p.0 - i, p.1 - j);
            let p2 = (p.0 - i, p.1 + j);
            let p3 = (p.0 + i, p.1 - j);
            let p4 = (p.0 + i, p.1 + j);
            for np in [p1, p2, p3, p4] {
                if is_free(board, np) {
                    v.push((np, s as usize));
                }
            }
        }
    }
    for i in 1..steps + 1 {
        let p1 = (p.0 - i, p.1);
        let p2 = (p.0 + i, p.1);
        for np in [p1, p2] {
            if is_free(board, np) {
                v.push((np, i as usize));
            }
        }
    }
    for j in 1..steps + 1 {
        let p1 = (p.0, p.1 - j);
        let p2 = (p.0, p.1 + j);
        for np in [p1, p2] {
            if is_free(board, np) {
                v.push((np, j as usize));
            }
        }
    }
    v
}

fn count_cheats(
    board: &[Vec<bool>],
    mut p: Pos,
    end: Pos,
    costs: &CostMap,
    steps: i64,
) -> HashMap<usize, usize> {
    let mut cheats = HashMap::new();
    while let Some(&(pp, dist)) = costs.get(&p) {
        for (cheat_pos, cc) in cheat_successors(board, p, steps) {
            let cheat_dist = (cheat_pos == end)
                .then_some(0)
                .or_else(|| costs.get(&cheat_pos).map(|&(_, c)| c));
            if let Some(cd) = cheat_dist {
                if cd + cc < dist {
                    *cheats.entry(dist - cd - cc).or_insert(0) += 1;
                }
            }
        }
        p = pp;
    }
    cheats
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
    let mut threshold = 100;
    let mut steps = 2;
    for arg in args {
        match arg.split(":").boxed()[..] {
            ["threshold", t] => threshold = t.parse().expect("threshold"),
            ["steps", s] => steps = s.parse().expect("steps"),
            _ => panic!("unexpected argument: {}", arg),
        }
    }

    let contents = fs::read_to_string(file_path).expect("Could not read file");

    let mut board: Vec<Vec<bool>> = Vec::new();
    let mut start = (0, 0);
    let mut end = (0, 0);
    for (i, line) in contents.lines().enumerate() {
        let mut row = Vec::new();
        for (j, c) in line.chars().enumerate() {
            match c {
                '#' => row.push(true),
                '.' => row.push(false),
                'S' => {
                    row.push(false);
                    start = (i as i64, j as i64);
                }
                'E' => {
                    row.push(false);
                    end = (i as i64, j as i64);
                }
                _ => panic!("bad item at ({}, {}): {}", i, j, c),
            }
        }
        board.push(row);
    }

    let distance_map = dijkstra_all(&end, |&p| board_successors(&board, p).into_iter());

    let cheats = count_cheats(&board, start, end, &distance_map, steps);

    let num_cheats_above_threshold: usize = cheats
        .iter()
        .map(|(&cheat, &count)| if cheat >= threshold { count } else { 0 })
        .sum();
    println!("{num_cheats_above_threshold} of at least {threshold}");
}
