use std::cmp::Ordering;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::fs;

mod disjoint_sets;

use disjoint_sets::DisjointSets;

#[derive(Hash)]
pub struct JunctionBox {
    pub x: u64,
    pub y: u64,
    pub z: u64,
}

impl JunctionBox {
    pub fn distance_to(&self, other: &JunctionBox) -> f64 {
        let dx = other.x.abs_diff(self.x) as f64;
        let dy = other.y.abs_diff(self.y) as f64;
        let dz = other.z.abs_diff(self.z) as f64;

        (dx * dx + dy * dy + dz * dz).sqrt()
    }
}

impl PartialEq for JunctionBox {
    fn eq(&self, other: &Self) -> bool {
        self.x == other.x && self.y == other.y && self.z == other.z
    }
}

impl Eq for JunctionBox {}

////////////////////////////////////////////////////////////////////////////////

#[derive(Clone)]
pub struct PossibleConnection {
    pub index1: usize,
    pub index2: usize,
    pub distance: f64,
}

impl PartialEq for PossibleConnection {
    fn eq(&self, other: &Self) -> bool {
        self.index1 == other.index1
            && self.index2 == other.index2
            && self.distance == other.distance
    }
}

impl Eq for PossibleConnection {}

impl PartialOrd for PossibleConnection {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.distance.partial_cmp(&other.distance)
    }
}

impl Ord for PossibleConnection {
    fn cmp(&self, other: &Self) -> Ordering {
        self.partial_cmp(other).unwrap()
    }
}

////////////////////////////////////////////////////////////////////////////////

fn first_size_estimate(
    boxes: &Vec<JunctionBox>,
    mut sorted_connections: BinaryHeap<Reverse<PossibleConnection>>,
    amount_pairs: usize,
) -> u64 {
    let mut disjoint_sets = DisjointSets::new();
    for _ in 0..boxes.len() {
        disjoint_sets.make_set();
    }

    for _ in 0..amount_pairs {
        let Reverse(conn) = sorted_connections.pop().unwrap();
        disjoint_sets.make_union(conn.index1, conn.index2);
    }

    let mut sets = disjoint_sets.get_sets();
    sets.sort_by_key(|s| Reverse(s.len()));

    let mut estimate: u64 = 1;
    for i in 0..3 {
        estimate *= sets[i].len() as u64;
    }

    estimate
}

fn solve(filename: &str, amount_pairs: usize) -> (u64, u64) {
    let raw_contents = fs::read_to_string(filename).expect("Can't read input file");
    let trimmed_contents = raw_contents.trim_end();

    let mut boxes: Vec<JunctionBox> = Vec::new();
    for line in trimmed_contents.lines() {
        let numbers: Vec<u64> = line.split(',').map(|s| s.parse().unwrap()).collect();

        boxes.push(JunctionBox {
            x: numbers[0],
            y: numbers[1],
            z: numbers[2],
        });
    }

    let mut sorted_connections: BinaryHeap<Reverse<PossibleConnection>> = BinaryHeap::new();
    for i in 0..boxes.len() {
        for j in (i + 1)..boxes.len() {
            let pc = PossibleConnection {
                index1: i,
                index2: j,
                distance: boxes[i].distance_to(&boxes[j]),
            };
            sorted_connections.push(Reverse(pc));
        }
    }

    let first_estimate = first_size_estimate(&boxes, sorted_connections.clone(), amount_pairs);
    (first_estimate, 0)
}

fn main() {
    let (example_first_estimate, _) = solve("src/input-example.txt", 10);
    println!("Result first estimate example: {}", example_first_estimate);
    assert_eq!(example_first_estimate, 40);
    // println!("Result amount paths example: {}", example_amount_paths);
    // assert_eq!(example_amount_paths, 40);
    println!();

    let (actual_first_estimate, _) = solve("src/input-actual.txt", 1000);
    println!("Result first estimate actual: {}", actual_first_estimate);
    assert_eq!(actual_first_estimate, 50760);
    // println!("Result amount paths actual: {}", actual_amount_paths);
    // assert_eq!(actual_amount_paths, 9897897326778);
    println!();

    println!("Done");
}
