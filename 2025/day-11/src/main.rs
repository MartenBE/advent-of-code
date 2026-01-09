use std::collections::{HashMap, VecDeque};
use std::fs;

#[derive(Copy, Clone, PartialEq, Eq)]
enum Color {
    White,
    Grey,
    Black,
}

fn dfs(
    cables: &HashMap<String, Vec<String>>,
    start_node: &str,
    target_node: Option<&str>,
) -> VecDeque<String> {
    let mut colors: HashMap<String, Color> = HashMap::new();
    let mut topological_sorted: VecDeque<String> = VecDeque::new();

    dfs_visit(
        cables,
        &mut colors,
        &mut topological_sorted,
        start_node,
        target_node,
    );

    topological_sorted
}

fn dfs_visit(
    cables: &HashMap<String, Vec<String>>,
    colors: &mut HashMap<String, Color>,
    topological_sorted: &mut VecDeque<String>,
    current_node: &str,
    target_node: Option<&str>,
) -> () {
    let target_reached = target_node.is_some_and(|tn| current_node == tn);

    match colors.get(current_node).copied().unwrap_or(Color::White) {
        Color::Grey => panic!("Cycle detected"),
        Color::Black => return,
        Color::White => {}
    }

    colors.insert(current_node.to_string(), Color::Grey);

    if !target_reached {
        if let Some(neighbors) = cables.get(current_node) {
            for neighbor in neighbors {
                dfs_visit(cables, colors, topological_sorted, &neighbor, target_node);
            }
        }
    }

    colors.insert(current_node.to_string(), Color::Black);
    topological_sorted.push_front(current_node.to_string());
}

fn count_paths(filename: &str) -> u64 {
    let cables = read_input(filename);
    let topological_sorted = dfs(&cables, "you", None);

    let counts: HashMap<String, u64> = HashMap::new();

    for node in &topological_sorted {
        dbg!(node);
    }

    0
}

fn read_input(filename: &str) -> HashMap<String, Vec<String>> {
    let raw_contents = fs::read_to_string(filename).expect("Can't read input file");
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
    let example_different_paths = count_paths("src/input-example.txt");
    println!(
        "Result different paths example: {}",
        example_different_paths
    );
    assert_eq!(example_different_paths, 5);
    // let example_different_paths_with_dac_and_fft =
    //     count_paths_with_dac_and_fft("src/input-example-2.txt");
    // println!(
    //     "Result different paths with dac and fft example: {}",
    //     example_different_paths_with_dac_and_fft
    // );
    // assert_eq!(example_different_paths_with_dac_and_fft, 2);
    println!();

    let actual_different_paths = count_paths("src/input-actual.txt");
    println!("Result different paths actual: {}", actual_different_paths);
    assert_eq!(actual_different_paths, 615);
    // let actual_different_paths_with_dac_and_fft =
    //     count_paths_with_dac_and_fft("src/input-actual.txt");
    // println!(
    //     "Result different paths with dac and fft actual: {}",
    //     actual_different_paths_with_dac_and_fft
    // );
    // assert_eq!(actual_different_paths_with_dac_and_fft, 2);
    println!();

    println!("Done");
}
