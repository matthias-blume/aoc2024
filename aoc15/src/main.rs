// Advent-of-Code 2024
// Day 15
// Author: Matthias Blume

use std::env;
use std::fs;

#[derive(Copy, Clone, Eq, PartialEq)]
enum Item {
    Empty,
    Wall,
    Box,
    BoxLh,
    BoxRh,
}
use Item::*;

type Row = Vec<Item>;
type Board = Vec<Row>;

#[derive(Copy, Clone)]
enum Dir {
    Left,
    Right,
    Up,
    Down,
}
use Dir::*;

type Pos = (usize, usize);

fn score_board(board: &Board) -> usize {
    let mut total = 0;
    for (i, row) in board.iter().enumerate() {
        for (j, &item) in row.iter().enumerate() {
            if item == Box || item == BoxLh {
                total += i * 100 + j;
            }
        }
    }
    total
}

fn new_pos(p: Pos, d: Dir) -> Pos {
    match d {
        Up => (p.0 - 1, p.1),
        Down => (p.0 + 1, p.1),
        Left => (p.0, p.1 - 1),
        Right => (p.0, p.1 + 1),
    }
}

fn lh(p: Pos) -> Pos {
    (p.0, p.1 - 1)
}

fn rh(p: Pos) -> Pos {
    (p.0, p.1 + 1)
}

fn can_push_from(board: &Board, p: Pos, d: Dir) -> bool {
    let pp = new_pos(p, d);
    match (board[pp.0][pp.1], d) {
        (Empty, _) => true,
        (Wall, _) => false,
        (Box, _) => can_push_from(board, pp, d),
        (BoxLh, Up | Down) => can_push_from(board, pp, d) && can_push_from(board, rh(pp), d),
        (BoxRh, Up | Down) => can_push_from(board, pp, d) && can_push_from(board, lh(pp), d),
        (BoxLh | BoxRh, Left | Right) => can_push_from(board, pp, d),
    }
}

fn push_from(board: &mut Board, p: Pos, d: Dir, i: Item) {
    let pp = new_pos(p, d);
    match (board[pp.0][pp.1], d) {
        (Box, _) => push_from(board, pp, d, Box),
        (BoxLh, Up | Down) => {
            push_from(board, pp, d, BoxLh);
            let rpp = rh(pp);
            push_from(board, rpp, d, BoxRh);
            board[rpp.0][rpp.1] = Empty;
        }
        (BoxRh, Up | Down) => {
            push_from(board, pp, d, BoxRh);
            let lpp = lh(pp);
            push_from(board, lpp, d, BoxLh);
            board[lpp.0][lpp.1] = Empty;
        }
        (bh @ (BoxLh | BoxRh), Left | Right) => push_from(board, pp, d, bh),
        _ => (),
    }
    board[pp.0][pp.1] = i;
}

fn move_robot_from(board: &mut Board, p: Pos, d: Dir) -> Pos {
    if can_push_from(board, p, d) {
        push_from(board, p, d, Empty);
        new_pos(p, d)
    } else {
        p
    }
}

fn dir_of(c: char) -> Dir {
    match c {
        '<' => Left,
        '>' => Right,
        '^' => Up,
        'v' => Down,
        _ => panic!("bad direction: {}", c),
    }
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

    let mut wide = false;
    if let Some(arg) = args.next() {
        wide = arg == "wide";
    };

    let contents = fs::read_to_string(file_path).expect("Could not read file");

    let mut board = Vec::new();
    let mut moving = false;
    let mut pos = (0, 0);
    let mut i = 0;
    for line in contents.lines() {
        if line.is_empty() {
            moving = true;
            continue;
        }
        if !moving {
            let mut j = 0;
            let mut row = Vec::new();
            for c in line.chars() {
                match c {
                    '#' => {
                        row.push(Wall);
                        if wide {
                            row.push(Wall);
                        }
                    }
                    '.' => {
                        row.push(Empty);
                        if wide {
                            row.push(Empty);
                        }
                    }
                    'O' => {
                        if wide {
                            row.push(BoxLh);
                            row.push(BoxRh);
                        } else {
                            row.push(Box);
                        }
                    }
                    '[' => row.push(BoxLh),
                    ']' => row.push(BoxRh),
                    '@' => {
                        row.push(Empty);
                        pos = (i, j);
                        if wide {
                            row.push(Empty);
                        }
                    }
                    _ => panic!("unexpected item: {}", c),
                }
                j += if wide { 2 } else { 1 };
            }
            board.push(row);
            i += 1;
        } else {
            for c in line.chars() {
                pos = move_robot_from(&mut board, pos, dir_of(c));
            }
        }
    }

    let score_part1 = score_board(&board);
    println!("Part 1: {score_part1}");
}
