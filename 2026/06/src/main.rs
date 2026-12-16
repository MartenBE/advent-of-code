use aoc::result_printer::print_results;
use petgraph::graphmap::UnGraphMap;
use std::collections::HashMap;
use std::collections::VecDeque;
use std::vec::Vec;

const ACTUAL: &str = include_str!("../input/actual.txt").trim_ascii_end();

fn build_graph(input: &str) -> UnGraphMap<usize, usize> {
    let mut graph = UnGraphMap::<usize, usize>::new();

    for line in input.lines() {
        let (from_node, to_nodes) = line.split_once("-").unwrap();

        for to_node in to_nodes.split(",") {
            graph.add_edge(from_node.parse().unwrap(), to_node.parse().unwrap(), 1);
        }
    }

    graph
}

fn distances_from_node(
    graph: &UnGraphMap<usize, usize>,
    start_node: usize,
) -> HashMap<usize, usize> {
    let mut to_visit: VecDeque<(usize, usize)> = VecDeque::new();
    let mut is_visited: HashMap<usize, usize> = HashMap::new();

    to_visit.push_back((start_node, 0));

    while let Some((node, depth)) = to_visit.pop_front() {
        if let std::collections::hash_map::Entry::Vacant(e) = is_visited.entry(node) {
            e.insert(depth);
            for neighbor_node in graph.neighbors(node) {
                to_visit.push_back((neighbor_node, depth + 1));
            }
        }
    }

    is_visited
}

fn triangulate(
    graph: &UnGraphMap<usize, usize>,
    node1: usize,
    node2: usize,
    node3: usize,
) -> usize {
    let distances1 = distances_from_node(graph, node1);
    let distances2 = distances_from_node(graph, node2);
    let distances3 = distances_from_node(graph, node3);

    for node in graph.nodes() {
        if distances1.get(&node) == distances2.get(&node)
            && distances2.get(&node) == distances3.get(&node)
        {
            return node;
        }
    }

    panic!("No triangulation found.")
}

fn center_value(graph: &UnGraphMap<usize, usize>) -> usize {
    let mut corner_nodes: Vec<usize> = Vec::new();

    for node in graph.nodes() {
        if graph.edges(node).count() == 2 {
            corner_nodes.push(node);
        }
    }

    assert_eq!(corner_nodes.len(), 4);

    triangulate(graph, corner_nodes[0], corner_nodes[1], corner_nodes[2])
}

fn origin(graph: &UnGraphMap<usize, usize>) -> usize {
    let distances_from_1 = distances_from_node(graph, 1);
    for node in graph.nodes() {
        if graph.edges(node).count() == 2 {
            println!("{:?}", node);
        }
    }

    panic!("No origin found.")
}

fn coordinates(graph: &UnGraphMap<usize, usize>, node: usize) -> String {
    let d1 = distances_from_node(graph, 1).get(&node).copied().unwrap();
    let d2 = distances_from_node(graph, 2).get(&node).copied().unwrap();
    let d3 = distances_from_node(graph, 3).get(&node).copied().unwrap();

    let origin = origin(graph);

    let max_size = graph.nodes().count();
    for x in 0..max_size {
        for y in 0..max_size {
            if d1 == x.abs_diff(47) + y.abs_diff(30)
                && d2 == x.abs_diff(29) + y.abs_diff(59)
                && d3 == x.abs_diff(56) + y.abs_diff(35)
            {
                println!("{},{}", x, y);

                let dorigin = distances_from_node(graph, origin)
                    .get(&node)
                    .copied()
                    .unwrap();
                if dorigin == x + y {
                    println!("FOUND");
                }
            }
        }
    }

    format!("")
}

fn main() {
    let graph = build_graph(ACTUAL);
    print_results(|| center_value(&graph), || coordinates(&graph, 2026));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../input/example.txt").trim_ascii_end();

    #[test]
    fn example_1() {
        assert_eq!(center_value(&build_graph(EXAMPLE)), 6);
    }

    #[test]
    fn actual_1() {
        assert_eq!(center_value(&build_graph(ACTUAL)), 1657);
    }

    #[test]
    fn actual_2() {
        let graph = build_graph(ACTUAL);
    }
}
