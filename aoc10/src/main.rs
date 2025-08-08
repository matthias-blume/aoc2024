// Advent-of-Code 2024
// Day 10
// Author: Matthias Blume

use std::collections::HashSet;
use std::env;
use std::fs;

type TerrainLine = Vec<u32>;
type Terrain = Vec<TerrainLine>;

type Dims = (usize, usize);
type Pos = (usize, usize);

fn track(terrain: &Terrain, dims: Dims, p: Pos, v: u32, reached: &mut HashSet<Pos>) -> usize {
    if terrain[p.1][p.0] != v {
        return 0;
    }
    if v == 9 {
        reached.insert(p);
        1
    } else {
        let vn = v + 1;
        let mut n = 0;
        if p.0 > 0 {
            n += track(terrain, dims, (p.0 - 1, p.1), vn, reached);
        }
        if p.1 > 0 {
            n += track(terrain, dims, (p.0, p.1 - 1), vn, reached);
        }
        if p.0 < dims.0 - 1 {
            n += track(terrain, dims, (p.0 + 1, p.1), vn, reached);
        }
        if p.1 < dims.1 - 1 {
            n += track(terrain, dims, (p.0, p.1 + 1), vn, reached);
        }
        n
    }
}

fn trailheads_score(terrain: &Terrain) -> (usize, usize) {
    let mut num_reached = 0;
    let mut num_paths = 0;
    let dims = (terrain[0].len(), terrain.len());
    for x in 0..dims.0 {
        for y in 0..dims.1 {
            let p = (x, y);
            let mut reached = HashSet::new();
            num_paths += track(terrain, dims, p, 0, &mut reached);
            num_reached += reached.len();
        }
    }
    (num_reached, num_paths)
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

    let mut terrain = Vec::new();
    for line in contents.lines() {
        terrain.push(
            line.chars()
                .map(|c| c.to_digit(10).expect("digit"))
                .collect(),
        );
    }

    let (num_reached, num_paths) = trailheads_score(&terrain);

    println!("Part 1: {num_reached}");
    println!("Part 2: {num_paths}");
}
