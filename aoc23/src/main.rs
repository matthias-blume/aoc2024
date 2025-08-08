// Advent-of-Code 2024
// Day 23
// Author: Matthias Blume

use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::iter::once;

use util::iter::*;

fn bron_kerbosch<'a>(
    n: &HashMap<&'a str, HashSet<&'a str>>,
    r: &Vec<&'a str>,
    p: &[&'a str],
    mut x: Vec<&'a str>,
    res: &mut Vec<Vec<&'a str>>,
) {
    if p.is_empty() && x.is_empty() {
        let mut rcopy = r.clone();
        rcopy.sort();
        res.push(rcopy);
    }
    for i in 0..p.len() {
	let v = p[i];
        let vn = n.get(v).expect("neighbors");
        bron_kerbosch(
            n,
            &r.iter().chain(once(&v)).cloned().collect(),
            &p[i..].iter().filter(|&&pn| vn.contains(pn)).cloned().collect::<Vec<_>>(),
            x.iter().filter(|&&xn| vn.contains(xn)).cloned().collect(),
            res,
        );
        x.push(v);
    }
}

fn all_cliques<'a>(n: &HashMap<&'a str, HashSet<&'a str>>) -> Vec<Vec<&'a str>> {
    let mut res = Vec::new();
    let p: Vec<&'a str> = n.keys().cloned().collect();
    bron_kerbosch(n, &Vec::new(), &p, Vec::new(), &mut res);
    res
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

    let mut network = HashMap::new();
    for line in contents.lines() {
        match line.split("-").boxed()[..] {
            [c1, c2] => {
                network.entry(c1).or_insert_with(HashSet::new).insert(c2);
                network.entry(c2).or_insert_with(HashSet::new).insert(c1);
            }
            _ => panic!("bad input: {}", line),
        }
    }

    let cv: Vec<_> = network.keys().collect();
    let n = cv.len();
    let mut count = 0;
    for i in 0..n {
        for j in i + 1..n {
            for k in j + 1..n {
                let (x, y, z) = (cv[i], cv[j], cv[k]);
		if network.get(x).map(|s| s.contains(y)).unwrap_or(false)
                    && network.get(y).map(|s| s.contains(z)).unwrap_or(false)
                    && network.get(z).map(|s| s.contains(x)).unwrap_or(false)
                    && (&x[0..1] == "t" || &y[0..1] == "t" || &z[0..1] == "t")
                {
                    count += 1;
                }
            }
        }
    }

    println!("Part 1: {count}");

    let cliques = all_cliques(&network);
    let max_clique = cliques
        .iter()
        .max_by(|x, y| x.len().cmp(&y.len()))
        .expect("max clique");
    let password = max_clique.join(",");

    println!("Part 2: {password}");
}
