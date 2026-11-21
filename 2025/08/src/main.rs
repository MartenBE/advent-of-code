use std::cmp::Reverse;

mod disjoint_sets;

use disjoint_sets::DisjointSets;

const EXAMPLE: &str = include_str!("../input/example.txt");
const ACTUAL: &str = include_str!("../input/actual.txt");

#[derive(Hash, PartialEq, Eq)]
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

////////////////////////////////////////////////////////////////////////////////

fn size_estimate(
    boxes: &[JunctionBox],
    connections: &[PossibleConnection],
    amount_pairs: usize,
) -> u64 {
    let mut disjoint_sets = DisjointSets::new();
    for _ in 0..boxes.len() {
        disjoint_sets.make_set();
    }

    for i in 0..amount_pairs {
        let conn = &connections[i];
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

fn length_estimate(boxes: &[JunctionBox], connections: &[PossibleConnection]) -> u64 {
    let mut disjoint_sets = DisjointSets::new();
    for _ in 0..boxes.len() {
        disjoint_sets.make_set();
    }

    let mut i = 0;
    let mut last_pair: Option<(usize, usize)> = None;
    while i < connections.len() && !disjoint_sets.is_all_same_set() {
        let conn = &connections[i];
        last_pair = Some((conn.index1, conn.index2));
        disjoint_sets.make_union(conn.index1, conn.index2);
        i += 1;
    }

    let (last_index1, last_index2) = last_pair.expect("no connections");
    boxes[last_index1].x * boxes[last_index2].x
}

fn solve(raw_contents: &str, amount_pairs: usize) -> (u64, u64) {
    let trimmed_contents = raw_contents.trim_end();

    let mut boxes: Vec<JunctionBox> = Vec::new();
    for line in trimmed_contents.lines() {
        let mut it = line.split(',').map(|s| s.parse::<u64>().unwrap());
        let x = it.next().expect("missing x");
        let y = it.next().expect("missing y");
        let z = it.next().expect("missing z");

        boxes.push(JunctionBox { x, y, z });
    }

    let amount_boxes = boxes.len();
    let mut connections: Vec<PossibleConnection> =
        Vec::with_capacity(amount_boxes * (amount_boxes - 1) / 2);
    for i in 0..amount_boxes {
        for j in (i + 1)..amount_boxes {
            connections.push(PossibleConnection {
                index1: i,
                index2: j,
                distance: boxes[i].distance_to(&boxes[j]),
            });
        }
    }

    connections.sort_unstable_by(|a, b| a.distance.partial_cmp(&b.distance).unwrap());

    let size_estimate = size_estimate(&boxes, &connections, amount_pairs);
    let length_estimate = length_estimate(&boxes, &connections);

    (size_estimate, length_estimate)
}

fn main() {
    let (example_size_estimate, example_length_estimate) = solve(EXAMPLE, 10);
    println!("Result size estimate example: {}", example_size_estimate);
    println!(
        "Result length estimate example: {}",
        example_length_estimate
    );
    println!();

    let (actual_size_estimate, actual_length_estimate) = solve(ACTUAL, 1000);
    println!("Result size estimate actual: {}", actual_size_estimate);
    println!("Result length estimate actual: {}", actual_length_estimate);
    println!();

    println!("Done");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE, 10), (40, 25272));
    }

    #[test]
    fn actual() {
        assert_eq!(solve(ACTUAL, 1000), (50760, 3206508875));
    }
}
