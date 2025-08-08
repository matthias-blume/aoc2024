// Advent-of-Code 2024
// Day 16
// Author: Matthias Blume

use pathfinding::directed::dijkstra::{dijkstra, dijkstra_all};
use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;

type Pos = (usize, usize);

#[derive(Eq, PartialEq, Copy, Clone, Hash)]
enum Dir {
    North,
    South,
    East,
    West,
}
use Dir::*;

type State = (Pos, Dir);

type CostMap = HashMap<State, (State, usize)>;

const TURN_COST: usize = 1000;
const MOVE_COST: usize = 1;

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

fn forward(p: Pos, d: Dir) -> Pos {
    match d {
        North => north(p),
        South => south(p),
        East => east(p),
        West => west(p),
    }
}

fn backward(p: Pos, d: Dir) -> Pos {
    match d {
        North => south(p),
        South => north(p),
        East => west(p),
        West => east(p),
    }
}

fn left(d: Dir) -> Dir {
    match d {
        North => West,
        West => South,
        South => East,
        East => North,
    }
}

fn right(d: Dir) -> Dir {
    match d {
        North => East,
        East => South,
        South => West,
        West => North,
    }
}

fn is_free(board: &[Vec<bool>], p: Pos) -> bool {
    !board[p.0][p.1]
}

fn board_successors(board: &[Vec<bool>], (p, d): State) -> Vec<(State, usize)> {
    let mut res = Vec::new();
    res.push(((p, left(d)), TURN_COST));
    res.push(((p, right(d)), TURN_COST));
    if is_free(board, forward(p, d)) {
        res.push(((forward(p, d), d), MOVE_COST));
    }
    res
}

fn is_on_path(costs: &CostMap, state: State, cost: usize) -> bool {
    if let Some(&(_, c)) = costs.get(&state) {
        c == cost
    } else {
        false
    }
}

fn trace_back(costs: &CostMap, end: Pos, totalcost: usize) -> HashSet<Pos> {
    let mut positions: HashSet<Pos> = HashSet::new();
    let mut visited_states: HashSet<State> = HashSet::new();
    let mut worklist: Vec<State> = Vec::new();

    positions.insert(end);

    for dir in [East, West, North, South] {
        let state = (end, dir);
        if is_on_path(costs, state, totalcost) {
            visited_states.insert(state);
            worklist.push(state);
        }
    }

    while let Some(state @ (pos, dir)) = worklist.pop() {
        let &(_, cost) = costs.get(&state).expect("cost");
        if cost >= TURN_COST {
            for d in [left(dir), right(dir)] {
                let nstate = (pos, d);
                if is_on_path(costs, nstate, cost - TURN_COST) && visited_states.insert(nstate) {
                    worklist.push(nstate);
                }
            }
        }
        if cost >= MOVE_COST {
            let npos = backward(pos, dir);
            let nstate = (npos, dir);
            if is_on_path(costs, nstate, cost - MOVE_COST) && visited_states.insert(nstate) {
                worklist.push(nstate);
                positions.insert(npos);
            }
        }
    }

    positions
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
                    start = (i, j);
                }
                'E' => {
                    row.push(false);
                    end = (i, j);
                }
                _ => panic!("bad item at ({}, {}): {}", i, j, c),
            }
        }
        board.push(row);
    }

    if let Some((_, cost)) = dijkstra(
        &(start, East),
        |&s| board_successors(&board, s).into_iter(),
        |&(p, _)| p == end,
    ) {
        println!("Part 1: cost is {cost}");

        let costs = dijkstra_all(&(start, East), |&s| board_successors(&board, s).into_iter());
        let mut positions = trace_back(&costs, end, cost);
        positions.insert(start);

        let npos = positions.len();

        println!("Part 2: {npos}");
    } else {
        println!("Part 1: no path");
    }
}
