use std::collections::HashMap;

const EXAMPLE: &str = include_str!("../input/example.txt");
const EXAMPLE_2: &str = include_str!("../input/example-2.txt");
const ACTUAL: &str = include_str!("../input/actual.txt");

fn dfs_visit(
    cables: &HashMap<String, Vec<String>>,
    cache: &mut HashMap<String, u64>,
    current_node: &str,
    target_node: &str,
) -> u64 {
    if current_node == target_node {
        return 1;
    }

    if let Some(&cached_count) = cache.get(current_node) {
        return cached_count;
    }

    let mut path_count = 0;
    if let Some(neighbors) = cables.get(current_node) {
        for neighbor in neighbors {
            path_count += dfs_visit(cables, cache, neighbor, target_node);
        }
    }

    cache.insert(current_node.to_string(), path_count);
    path_count
}

fn count_paths(cables: &HashMap<String, Vec<String>>, start_node: &str, target_node: &str) -> u64 {
    let mut cache: HashMap<String, u64> = HashMap::new();
    dfs_visit(&cables, &mut cache, start_node, target_node)
}

fn count_paths_with_dac_and_fft(
    cables: &HashMap<String, Vec<String>>,
    start_node: &str,
    intermediate_node_1: &str,
    intermediate_node_2: &str,
    target_node: &str,
) -> u64 {
    let mut count: u64 = count_paths(cables, start_node, intermediate_node_1)
        * count_paths(cables, intermediate_node_1, intermediate_node_2)
        * count_paths(cables, intermediate_node_2, target_node);

    count += count_paths(cables, start_node, intermediate_node_2)
        * count_paths(cables, intermediate_node_2, intermediate_node_1)
        * count_paths(cables, intermediate_node_1, target_node);

    count
}

fn read_input(raw_contents: &str) -> HashMap<String, Vec<String>> {
    let trimmed_contents = raw_contents.trim_end();

    let mut cables: HashMap<String, Vec<String>> = HashMap::new();
    for line in trimmed_contents.lines() {
        let (node, neighbors_str) = line.split_once(":").unwrap();
        let neighbors: Vec<String> = neighbors_str
            .trim()
            .split_whitespace()
            .map(str::to_string)
            .collect();
        cables.insert(node.to_string(), neighbors);
    }

    cables
}

fn main() {
    let example_cables = read_input(EXAMPLE);
    let example_different_paths = count_paths(&example_cables, "you", "out");
    println!(
        "Result different paths example: {}",
        example_different_paths
    );

    let example_cables_2 = read_input(EXAMPLE_2);
    let example_different_paths_with_dac_and_fft =
        count_paths_with_dac_and_fft(&example_cables_2, "svr", "dac", "fft", "out");
    println!(
        "Result different paths with dac and fft example: {}",
        example_different_paths_with_dac_and_fft
    );
    println!();

    let actual_cables = read_input(ACTUAL);
    let actual_different_paths = count_paths(&actual_cables, "you", "out");
    println!("Result different paths actual: {}", actual_different_paths);
    let actual_different_paths_with_dac_and_fft =
        count_paths_with_dac_and_fft(&actual_cables, "svr", "dac", "fft", "out");
    println!(
        "Result different paths with dac and fft actual: {}",
        actual_different_paths_with_dac_and_fft
    );
    println!();

    println!("Done");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(count_paths(&read_input(EXAMPLE), "you", "out"), 5);
        assert_eq!(
            count_paths_with_dac_and_fft(&read_input(EXAMPLE_2), "svr", "dac", "fft", "out"),
            2
        );
    }

    #[test]
    fn actual() {
        let cables = read_input(ACTUAL);
        assert_eq!(count_paths(&cables, "you", "out"), 615);
        assert_eq!(
            count_paths_with_dac_and_fft(&cables, "svr", "dac", "fft", "out"),
            303012373210128
        );
    }
}
