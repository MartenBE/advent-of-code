use aoc::result_printer::print_results;
use std::cmp::Reverse;

mod disjoint_sets;

use disjoint_sets::DisjointSets;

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

fn size_estimate_of(
    boxes: &[JunctionBox],
    connections: &[PossibleConnection],
    amount_pairs: usize,
) -> u64 {
    let mut disjoint_sets = DisjointSets::new();
    for _ in 0..boxes.len() {
        disjoint_sets.make_set();
    }

    for conn in connections.iter().take(amount_pairs) {
        disjoint_sets.make_union(conn.index1, conn.index2);
    }

    let mut sets = disjoint_sets.get_sets();
    sets.sort_by_key(|s| Reverse(s.len()));

    let mut estimate: u64 = 1;
    for set in sets.iter().take(3) {
        estimate *= set.len() as u64;
    }

    estimate
}

fn length_estimate_of(boxes: &[JunctionBox], connections: &[PossibleConnection]) -> u64 {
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

fn parse_sorted_connections(contents: &str) -> (Vec<JunctionBox>, Vec<PossibleConnection>) {
    let mut boxes: Vec<JunctionBox> = Vec::new();
    for line in contents.trim_end().lines() {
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

    (boxes, connections)
}

fn size_estimate(contents: &str, amount_pairs: usize) -> u64 {
    let (boxes, connections) = parse_sorted_connections(contents);
    size_estimate_of(&boxes, &connections, amount_pairs)
}

fn length_estimate(contents: &str) -> u64 {
    let (boxes, connections) = parse_sorted_connections(contents);
    length_estimate_of(&boxes, &connections)
}

fn main() {
    print_results(|| size_estimate(ACTUAL, 1000), || length_estimate(ACTUAL));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../input/example.txt");

    #[test]
    fn example_1() {
        assert_eq!(size_estimate(EXAMPLE, 10), 40);
    }

    #[test]
    fn actual_1() {
        assert_eq!(size_estimate(ACTUAL, 1000), 50760);
    }

    #[test]
    fn example_2() {
        assert_eq!(length_estimate(EXAMPLE), 25272);
    }

    #[test]
    fn actual_2() {
        assert_eq!(length_estimate(ACTUAL), 3206508875);
    }
}
