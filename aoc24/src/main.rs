// Advent-of-Code 2024
// Day 24
// Author: Matthias Blume

use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::fmt;

use util::iter::*;

#[derive(Clone, Copy)]
enum UnOp {
    Id,
    Not,
}
use UnOp::*;

#[derive(Clone, Copy)]
enum BinOp {
    And,
    Or,
    Xor,
}
use BinOp::*;

#[derive(Eq, PartialEq, Hash, Copy, Clone)]
enum Wire<'a> {
    X(usize),
    Y(usize),
    Z(usize),
    Other(&'a str),
}
use Wire::*;

impl<'a> Wire<'a> {
    fn from(name: &'a str) -> Self {
        match (&name[0..1], name[1..].parse::<usize>()) {
            ("x", Ok(bits)) => X(bits),
            ("y", Ok(bits)) => Y(bits),
            ("z", Ok(bits)) => Z(bits),
            _ => Other(name),
        }
    }
}

impl fmt::Display for Wire<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
	match self {
	    Other(name) => write!(f, "{}", name),
	    X(bit) => write!(f, "x{:02}", bit),
	    Y(bit) => write!(f, "y{:02}", bit),
	    Z(bit) => write!(f, "z{:02}", bit),
	}
    }
}

struct Gate<'a> {
    op: BinOp,
    input1: Wire<'a>,
    input2: Wire<'a>,
    output: Wire<'a>,
}

struct Circuit<'a> {
    bits: usize,
    gates: Vec<Gate<'a>>,
    gates_by_wire: HashMap<Wire<'a>, usize>,
}

#[derive(Clone, Copy)]
struct PassiveGate<'a> {
    op: BinOp,
    input: Wire<'a>,
    output: Wire<'a>,
}

struct ActiveGate<'a> {
    op: UnOp,
    output: Wire<'a>,
}

struct CircuitState<'a> {
    bits: usize,
    passive: HashMap<Wire<'a>, Vec<PassiveGate<'a>>>,
    active: HashMap<Wire<'a>, Vec<ActiveGate<'a>>>,
    pending: Vec<Wire<'a>>,
    x: u64,
    y: u64,
    z: u64,
    other_ones: HashSet<&'a str>,
}

impl<'a> CircuitState<'a> {
    fn new(circuit: &Circuit<'a>) -> Self {
        let mut passive = HashMap::new();
        for gate in circuit.gates.iter() {
            passive
                .entry(gate.input1)
                .or_insert_with(Vec::new)
                .push(PassiveGate {
                    op: gate.op,
                    input: gate.input2,
                    output: gate.output,
                });
            passive
                .entry(gate.input2)
                .or_insert_with(Vec::new)
                .push(PassiveGate {
                    op: gate.op,
                    input: gate.input1,
                    output: gate.output,
                });
        }
        CircuitState {
            bits: circuit.bits,
            passive,
            active: HashMap::new(),
            pending: Vec::new(),
            x: 0,
            y: 0,
            z: 0,
            other_ones: HashSet::new(),
        }
    }

    fn wire_value(&self, wire: &Wire<'a>) -> bool {
        match wire {
            X(bits) => self.x & (1 << bits) != 0,
            Y(bits) => self.y & (1 << bits) != 0,
            Z(bits) => self.z & (1 << bits) != 0,
            Other(name) => self.other_ones.contains(name),
        }
    }

    fn activate_wire(&mut self, wire: Wire<'a>, value: bool) {
        self.pending.push(wire);
        if value {
            match wire {
                X(bit) => self.x |= 1 << bit,
                Y(bit) => self.y |= 1 << bit,
                Z(bit) => self.z |= 1 << bit,
                Other(name) => {
                    self.other_ones.insert(name);
                }
            }
        }
    }

    fn init_wires(&mut self, inputs: &Vec<(Wire<'a>, bool)>) {
        for &(wire, value) in inputs {
            self.activate_wire(wire, value);
        }
    }

    fn init_wires_xy(&mut self, x: u64, y: u64) {
        self.x = x;
        self.y = y;
        for bit in 0..self.bits {
            self.pending.push(X(bit));
            self.pending.push(Y(bit));
        }
    }

    fn settle(&mut self) {
        while let Some(wire) = self.pending.pop() {
            let value = self.wire_value(&wire);
            if let Some(activated) = self.passive.remove(&wire) {
                for a in activated.iter() {
                    match (a.op, value) {
                        (And, false) => self.activate_wire(a.output, false),
                        (And, true) | (Or, false) | (Xor, false) => {
                            self.active.entry(a.input).or_default().push(ActiveGate {
                                op: Id,
                                output: a.output,
                            });
                        }
                        (Or, true) => self.activate_wire(a.output, true),
                        (Xor, true) => {
                            self.active.entry(a.input).or_default().push(ActiveGate {
                                op: Not,
                                output: a.output,
                            });
                        }
                    }
                }
            }
            if let Some(triggered) = self.active.remove(&wire) {
                for t in triggered {
                    match t.op {
                        Id => self.activate_wire(t.output, value),
                        Not => self.activate_wire(t.output, !value),
                    }
                }
            }
        }
    }
}

impl<'a> Circuit<'a> {
    fn run_xy(&self, x: u64, y: u64) -> u64 {
        let mut state = CircuitState::new(self);
        state.init_wires_xy(x, y);
        state.settle();
        state.z
    }

    fn test_adder(&self) -> Option<usize> {
        if self.run_xy(0, 0) & 1 != 0
            || self.run_xy(0, 1) & 1 != 1
            || self.run_xy(1, 0) & 1 != 1
            || self.run_xy(1, 1) & 1 != 0
        {
            return Some(0);
        };
        for bit in 1..self.bits {
            let one = 1 << (bit as u64); // 0100..00
            let b = one - 1; // 0011..11
            if self.run_xy(0, 0) & one != 0
                || self.run_xy(b, 0) & one != 0
                || self.run_xy(1, 0) & one != 0
                || self.run_xy(0, b) & one != 0
                || self.run_xy(0, 1) & one != 0
                || self.run_xy(b, 1) & one == 0
                || self.run_xy(1, b) & one == 0
                || self.run_xy(b, b) & one == 0
                || self.run_xy(one, 0) & one == 0
                || self.run_xy(0, one) & one == 0
                || self.run_xy(one, one) & one != 0
                || self.run_xy(one, b) & one == 0
                || self.run_xy(b, one) & one == 0
                || self.run_xy(one + 1, b) & one != 0
                || self.run_xy(b, one + 1) & one != 0
                || self.run_xy(one + b, 1) & one != 0
                || self.run_xy(1, one + b) & one != 0
                || self.run_xy(one + b, one + 1) & one == 0
                || self.run_xy(one + 1, one + b) & one == 0
            {
                return Some(bit);
            }
        }
        let one = 1 << self.bits;
        let b = one - 1;
        if self.run_xy(0, 0) & one != 0
            || self.run_xy(b, 1) & one == 0
            || self.run_xy(1, b) & one == 0
            || self.run_xy(b, b) & one == 0
        {
            Some(self.bits)
        } else {
            None
        }
    }

    fn rec_topo(&self, visited: &mut HashSet<Wire<'a>>, wire: Wire<'a>, gates: &mut Vec<usize>) {
        if visited.contains(&wire) {
            return;
        }
        visited.insert(wire);
        if let Some(&windex) = self.gates_by_wire.get(&wire) {
            gates.push(windex);
            let gate = &self.gates[windex];
            self.rec_topo(visited, gate.input1, gates);
            self.rec_topo(visited, gate.input2, gates);
        }
    }

    fn topo(&self) -> (Vec<usize>, Vec<usize>) {
        let mut gates = Vec::new();
        let mut index_by_bit = Vec::new();
        let mut visited = HashSet::new();
        for bit in 0..self.bits + 1 {
            index_by_bit.push(gates.len());
            self.rec_topo(&mut visited, Z(bit), &mut gates);
        }
        (gates, index_by_bit)
    }

    fn fix_adder_rec(&mut self, swapped: &mut HashSet<usize>, bit_error: usize) -> bool {
        if swapped.len() >= 8 {
            return false;
        }
        let (gates, index_by_bit) = self.topo();
        let start_index = index_by_bit[bit_error];
	for i in start_index..gates.len() {
	    let gi = gates[i];
            if swapped.contains(&gi) {
                continue;
            }
            for &gj in gates[i + 1..].iter() {
                if swapped.contains(&gj) {
                    continue;
                }
                let out_i = self.gates[gi].output;
                let out_j = self.gates[gj].output;
                self.gates[gi].output = out_j;
                self.gates[gj].output = out_i;
                if let Some(new_bit_error) = self.test_adder() {
                    if new_bit_error > bit_error {
                        swapped.insert(gi);
                        swapped.insert(gj);
                        if self.fix_adder_rec(swapped, new_bit_error) {
                            return true;
                        }
                        swapped.remove(&gi);
                        swapped.remove(&gj);
                    }
                    self.gates[gi].output = out_i;
                    self.gates[gj].output = out_j;
                } else {
                    swapped.insert(gi);
                    swapped.insert(gj);
                    return true;
                }
            }
        }
        false
    }

    fn fix_adder(&mut self) -> Option<Vec<usize>> {
        let bit_error = match self.test_adder() {
            None => return Some(Vec::new()),
            Some(be) => be,
        };
        let mut swapped = HashSet::new();
        if self.fix_adder_rec(&mut swapped, bit_error) {
            Some(swapped.into_iter().collect())
        } else {
            None
        }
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

    let contents = fs::read_to_string(file_path).expect("Could not read file");

    let mut wires = Vec::new();
    let mut gates = Vec::new();
    let mut gates_by_wire = HashMap::new();

    for line in contents.lines() {
        match line.split_whitespace().boxed()[..] {
            [w, "0"] => wires.push((Wire::from(&w[0..w.len() - 1]), false)),
            [w, "1"] => wires.push((Wire::from(&w[0..w.len() - 1]), true)),
            [in1, oper, in2, "->", out] => {
                let op = match oper {
                    "AND" => And,
                    "OR" => Or,
                    "XOR" => Xor,
                    _ => panic!("bad operator: {}", oper),
                };
                let output = Wire::from(out);
                gates_by_wire.insert(output, gates.len());
                gates.push(Gate {
                    op,
                    input1: Wire::from(in1),
                    input2: Wire::from(in2),
                    output,
                });
            }
            [] => (),
            _ => panic!("bad input: {}", line),
        }
    }

    let mut circuit = Circuit {
        bits: 45,
        gates,
        gates_by_wire,
    };

    let mut state = CircuitState::new(&circuit);
    state.init_wires(&wires);
    state.settle();
    let readout = state.z;

    println!("Part 1: {readout}");

    if let Some(swapped) = circuit.fix_adder() {
        let mut names = swapped
            .into_iter()
            .map(|i| circuit.gates[i].output.to_string())
            .collect::<Vec<_>>();
        names.sort();
        let fix = names.join(",");
        println!("Part 2: fixed: {}", fix);
    } else {
        println!("Part 2: circuit not fixable");
    }
}
