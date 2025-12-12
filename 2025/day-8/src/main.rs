use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::fmt;
use std::fs;

mod disjoint_sets;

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

pub struct PossibleConnection<'a> {
    pub j1: &'a JunctionBox,
    pub j2: &'a JunctionBox,
}

impl<'a> PossibleConnection<'a> {
    pub fn length(&self) -> f64 {
        self.j1.distance_to(self.j2)
    }
}

impl<'a> PartialEq for PossibleConnection<'a> {
    fn eq(&self, other: &Self) -> bool {
        self.j1 == other.j1 && self.j2 == other.j2
    }
}

impl<'a> Eq for PossibleConnection<'a> {}

impl<'a> PartialOrd for PossibleConnection<'a> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.length().partial_cmp(&other.length())
    }
}

impl Ord for PossibleConnection<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.partial_cmp(other).unwrap()
    }
}

impl<'a> fmt::Display for PossibleConnection<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Connection from ({}, {}, {}) to ({}, {}, {}) with length {:.2}",
            self.j1.x,
            self.j1.y,
            self.j1.z,
            self.j2.x,
            self.j2.y,
            self.j2.z,
            self.length()
        )
    }
}

////////////////////////////////////////////////////////////////////////////////

fn solve(filename: &str) -> (u64, u64) {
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

    let mut sorted_connections: BinaryHeap<PossibleConnection> = BinaryHeap::new();
    for i in 0..boxes.len() {
        for j in (i + 1)..boxes.len() {
            let pc = PossibleConnection {
                j1: &boxes[i],
                j2: &boxes[j],
            };
            sorted_connections.push(pc);
        }
    }

    (0, 0)
}

fn main() {
    let (example_amount_splits, example_amount_paths) = solve("src/input-example.txt");
    println!("Result amount splits example: {}", example_amount_splits);
    assert_eq!(example_amount_splits, 21);
    println!("Result amount paths example: {}", example_amount_paths);
    assert_eq!(example_amount_paths, 40);
    println!();

    let (actual_amount_splits, actual_amount_paths) = solve("src/input-actual.txt");
    println!("Result amount splits actual: {}", actual_amount_splits);
    assert_eq!(actual_amount_splits, 1550);
    println!("Result amount paths actual: {}", actual_amount_paths);
    assert_eq!(actual_amount_paths, 9897897326778);
    println!();

    println!("Done");
}
