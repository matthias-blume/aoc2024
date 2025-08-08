// Advent-of-Code 2024
// Day 06
// Author: Matthias Blume

use std::collections::HashSet;
use std::env;
use std::fs;

#[derive(Copy, Clone, Hash, Eq, PartialEq)]
enum Direction {
    E,
    W,
    N,
    S,
}

type Pos = (usize, usize);
type Board = HashSet<Pos>;
type Guard = (Direction, Pos);

fn parse_board_line(line: &str, i: usize, board: &mut Board) -> (Option<Guard>, usize) {
    let mut j = 0;
    let mut guard = None;
    for c in line.chars() {
        match c {
            '#' => {
                board.insert((i, j));
            }
            '.' => (),
            '^' => guard = Some((Direction::N, (i, j))),
            'v' => guard = Some((Direction::S, (i, j))),
            '>' => guard = Some((Direction::E, (i, j))),
            '<' => guard = Some((Direction::W, (i, j))),
            _ => panic!("illegal board character: {}", c),
        }
        j += 1;
    }
    (guard, j)
}

fn parse_board(contents: &str) -> (Board, Guard, Pos) {
    let mut guard = None;
    let mut board = HashSet::new();
    let mut width = 0;
    let mut i = 0;
    for line in contents.lines() {
        match (guard, parse_board_line(line, i, &mut board)) {
            (None, (g, w)) => {
                guard = g;
                width = w;
            }
            (_, (None, w)) => width = w,
            _ => panic!("More than one guard!"),
        }
        i += 1;
    }
    (board, guard.expect("a guard"), (i, width))
}

fn count_visited(board: &Board, guard: Guard, (h, w): Pos) -> Option<usize> {
    let mut visited = HashSet::new();
    let mut states = HashSet::new();
    let (mut dir, (mut i, mut j)) = guard;
    loop {
        visited.insert((i, j));
        let state = (dir, i, j);
        if states.contains(&state) {
            return None;
        }
        states.insert(state);
        match dir {
            Direction::N if i == 0 => break,
            Direction::W if j == 0 => break,
            Direction::S if i == h - 1 => break,
            Direction::E if j == w - 1 => break,
            Direction::N if board.contains(&(i - 1, j)) => dir = Direction::E,
            Direction::N => i -= 1,
            Direction::E if board.contains(&(i, j + 1)) => dir = Direction::S,
            Direction::E => j += 1,
            Direction::S if board.contains(&(i + 1, j)) => dir = Direction::W,
            Direction::S => i += 1,
            Direction::W if board.contains(&(i, j - 1)) => dir = Direction::N,
            Direction::W => j -= 1,
        }
    }
    Some(visited.len())
}

fn count_loops(mut board: Board, guard: Guard, dim: Pos) -> usize {
    let mut num_loops = 0;
    let (_, guard_pos) = guard;
    let (h, w) = dim;
    for i in 0..h {
        for j in 0..w {
            let p = (i, j);
            if p != guard_pos && !board.contains(&p) {
                board.insert(p);
                if count_visited(&board, guard, dim).is_none() {
                    num_loops += 1;
                }
                board.remove(&p);
            }
        }
    }
    num_loops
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

    let (board, guard, dim) = parse_board(&contents);
    if let Some(num_visited) = count_visited(&board, guard, dim) {
        println!("Part 1: {num_visited}");
    } else {
        println!("Part 1: looping!");
    }

    let num_loops = count_loops(board, guard, dim);
    println!("Part 2: {num_loops}");
}
