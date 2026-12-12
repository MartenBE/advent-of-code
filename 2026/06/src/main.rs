use aoc::result_printer::print_results;
use petgraph::graph::UnGraph;

const ACTUAL: &str = include_str!("../input/actual.txt").trim_ascii_end();

fn build_graph(input: &str) -> UnGraph<(), ()> {
    let mut graph = UnGraph::<(), ()>::new_undirected();

    for line in input.lines() {
        let (from_node, to_nodes) = line.split_once("-").unwrap();

        for to_node in to_nodes.split(",") {
            graph.extend_with_edges(&[(
                from_node.parse::<u32>().unwrap(),
                to_node.parse::<u32>().unwrap(),
            )]);
        }
    }

    graph
}

fn center_value(_graph: &UnGraph<(), ()>) -> usize {
    0
}

fn main() {
    let graph = build_graph(ACTUAL);
    print_results(|| center_value(&graph), || 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../input/actual.txt").trim_ascii_end();

    #[test]
    fn example_1() {
        let graph = build_graph(EXAMPLE);
        assert_eq!(center_value(&graph), 6);
    }

    #[test]
    fn actual_1() {}

    #[test]
    fn example_2() {}

    #[test]
    fn actual_2() {}
}
