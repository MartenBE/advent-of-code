use std::collections::HashMap;
use std::fs;

// Graph has no cycles, so no need for a visited structure.
fn count_paths_to_out(cables: &HashMap<String, Vec<String>>, current_node: &String) -> u64 {
    if current_node == "out" {
        return 1;
    }

    let mut count: u64 = 0;
    for neighbor in &cables[current_node] {
        count += count_paths_to_out(cables, &neighbor);
    }

    count
}

fn solve(filename: &str) -> (u64, u64) {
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

    let start = String::from("you");
    let amount_paths_to_out = count_paths_to_out(&cables, &start);

    (amount_paths_to_out, 0)
}

fn main() {
    let (example_different_paths, example_2) = solve("src/input-example.txt");
    println!(
        "Result different paths example: {}",
        example_different_paths
    );
    assert_eq!(example_different_paths, 5);
    // println!("Result 2 example: {}", example_2);
    // assert_eq!(example_2, 0);
    println!();

    let (actual_different_paths, actual_2) = solve("src/input-actual.txt");
    println!("Result different paths actual: {}", actual_different_paths);
    assert_eq!(actual_different_paths, 615);
    // println!("Result 2 actual: {}", actual_2);
    // assert_eq!(actual_2, 0);
    println!();

    println!("Done");
}
