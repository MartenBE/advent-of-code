use std::fs;

fn solve(filename: &str) -> (u64, u64) {
    let raw_contents = fs::read_to_string(filename).expect("Can't read input file");
    let trimmed_contents = raw_contents.trim_end();

    for line in trimmed_contents.lines() {}

    (0, 0)
}

fn main() {
    let (example_1, example_2) = solve("src/input-example.txt");
    println!("Result 1 example: {}", example_1);
    // assert_eq!(example_1, 0);
    println!("Result 2 example: {}", example_2);
    // assert_eq!(example_2, 0);
    println!();

    let (actual_1, actual_2) = solve("src/input-actual.txt");
    println!("Result 1 actual: {}", actual_1);
    // assert_eq!(actual_1, 0);
    println!("Result 2 actual: {}", actual_2);
    // assert_eq!(actual_2, 0);
    println!();

    println!("Done");
}
