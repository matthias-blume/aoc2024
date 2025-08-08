// Advent-of-Code 2024
// Day 21
// Author: Matthias Blume

use pathfinding::directed::dijkstra::dijkstra;
use std::collections::HashMap;
use std::env;
use std::fs;

#[derive(Eq, PartialEq, Clone, Copy, Hash, Debug)]
enum Control {
    Up,
    Down,
    Left,
    Right,
    Push,
}
use Control::*;

#[derive(Eq, PartialEq, Clone, Copy, Hash, Debug)]
enum NumPadKey {
    Digit(u8),
    Action,
}
use NumPadKey::*;

struct Controller<T> {
    // costs.get(&(prev, cur)) is the cost of pressing cur after previously
    // having pressed prev:
    costs: HashMap<(T, T), usize>,
}

fn push_cost(c_opt: &Option<Controller<Control>>, prev: Control, ctrl: Control) -> usize {
    match c_opt {
        None => 1,
        Some(c) => *c.costs.get(&(prev, ctrl)).expect("parent push cost"),
    }
}

impl<T> Controller<T>
where
    T: std::hash::Hash + Eq + Copy,
{
    fn create(board: Vec<Vec<Option<T>>>, parent: &Option<Controller<Control>>) -> Self {
        let h = board.len() as i64;
        let w = board[0].len() as i64;
        let mut costs = HashMap::new();
        for i1 in 0..h {
            for j1 in 0..w {
                let x = match board[i1 as usize][j1 as usize] {
                    None => continue,
                    Some(x) => x,
                };
                for i2 in 0..h {
                    for j2 in 0..w {
                        let y = match board[i2 as usize][j2 as usize] {
                            None => continue,
                            Some(y) => y,
                        };
                        if let Some((_, cost)) = dijkstra(
                            &(i1, j1, false, Push),
                            |&(i, j, pushed, prev)| {
                                let follow = if pushed {
                                    vec![]
                                } else if i == i2 && j == j2 {
                                    vec![((i, j, true, Push), push_cost(parent, prev, Push))]
                                } else {
                                    [
                                        ((i - 1, j, false, Up), push_cost(parent, prev, Up)),
                                        ((i + 1, j, false, Down), push_cost(parent, prev, Down)),
                                        ((i, j - 1, false, Left), push_cost(parent, prev, Left)),
                                        ((i, j + 1, false, Right), push_cost(parent, prev, Right)),
                                    ]
                                    .into_iter()
                                    .filter(|&((i, j, _, _), _)| {
                                        i >= 0
                                            && j >= 0
                                            && i < h
                                            && j < w
                                            && board[i as usize][j as usize].is_some()
                                    })
                                    .collect()
                                };
                                follow.into_iter()
                            },
                            |&(_, _, pushed, _)| pushed,
                        ) {
                            costs.insert((x, y), cost);
                        } else {
                            panic!("no path from ({}, {}) to ({}, {})", i1, j1, i2, j2);
                        }
                    }
                }
            }
        }
        Controller { costs }
    }
}

impl Controller<NumPadKey> {
    fn new(parent: &Option<Controller<Control>>) -> Self {
        let board = vec![
            vec![Some(Digit(7)), Some(Digit(8)), Some(Digit(9))],
            vec![Some(Digit(4)), Some(Digit(5)), Some(Digit(6))],
            vec![Some(Digit(1)), Some(Digit(2)), Some(Digit(3))],
            vec![None, Some(Digit(0)), Some(Action)],
        ];
        Self::create(board, parent)
    }

    fn sequence_cost(&self, start: NumPadKey, seq: &[NumPadKey]) -> usize {
        let mut total = 0;
        let mut cur = start;
        for &k in seq {
            total += self.costs.get(&(cur, k)).expect("cost");
            cur = k;
        }
        total
    }
}

impl Controller<Control> {
    fn new(parent: &Option<Controller<Control>>) -> Self {
        let board = vec![
            vec![None, Some(Up), Some(Push)],
            vec![Some(Left), Some(Down), Some(Right)],
        ];
        Self::create(board, parent)
    }
}

fn parse_numpadkeys(spec: &str) -> Vec<NumPadKey> {
    let mut result = Vec::new();
    for ch in spec.chars() {
        let c = match ch {
            'A' => Action,
            c if c.is_ascii_digit() => Digit(c.to_digit(10).expect("digit") as u8),
            _ => panic!("bad control character: {}", ch),
        };
        result.push(c);
    }
    result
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
    let mut chain_length = 2;
    if let Some(arg) = args.next() {
        chain_length = arg.parse().expect("chain length");
    }

    let mut remote_controller = None;
    for _ in 0..chain_length {
        remote_controller = Some(Controller::<Control>::new(&remote_controller));
    }
    let controller = Controller::<NumPadKey>::new(&remote_controller);

    let contents = fs::read_to_string(file_path).expect("Could not read file");

    let mut total = 0;
    for line in contents.lines() {
        let factor: usize = line[0..line.len() - 1].parse().expect("factor");
        let seq = parse_numpadkeys(line);
        total += factor * controller.sequence_cost(Action, &seq);
    }
    println!("Total: {total}");
}
