use std::fs;

struct JunctionBox {
    x: u64,
    y: u64,
    z: u64,
}

fn solve(filename: &str) -> (u64, u64) {
    let raw_contents = fs::read_to_string(filename).expect("Can't read input file");
    let trimmed_contents = raw_contents.trim_end();

    let mut boxes: Vec<JunctionBox> = Vec::new();
    for line in trimmed_contents.lines() {
        let numbers : Vec<u64>= line.split(',').map(|s| s.parse().unwrap()).collect();

        boxes.push(JunctionBox {
            x: numbers[0],
            y: numbers[1],
            z: numbers[2],
        });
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
