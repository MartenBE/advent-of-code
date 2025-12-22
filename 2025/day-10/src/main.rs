use std::fs;

fn solve(filename: &str) -> (u64, u64) {
    let raw_contents = fs::read_to_string(filename).expect("Can't read input file");
    let trimmed_contents = raw_contents.trim_end();

    for line in trimmed_contents.lines() {}

    (0, 0)
}

fn main() {
    let (example_max_area, example_max_redgreen_area) = solve("src/input-example.txt");
    println!("Result max area example: {}", example_max_area);
    assert_eq!(example_max_area, 50);
    println!(
        "Result max redgreen area example: {}",
        example_max_redgreen_area
    );
    assert_eq!(example_max_redgreen_area, 24);
    println!();

    let (actual_max_area, actual_max_redgreen_area) = solve("src/input-actual.txt");
    println!("Result max area actual: {}", actual_max_area);
    assert_eq!(actual_max_area, 4760959496);
    println!(
        "Result max redgreen area actual: {}",
        actual_max_redgreen_area
    );
    assert_eq!(actual_max_redgreen_area, 1343576598);
    println!();

    println!("Done");
}
