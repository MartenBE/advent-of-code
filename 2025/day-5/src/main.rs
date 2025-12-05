use std::fs;

fn solve(filename: &str) -> (u32, u32) {
    let raw_contents = fs::read_to_string(filename).expect("Can't read input file");
    let trimmed_contents = raw_contents.trim_end();

    let mut lines = trimmed_contents.lines();

    for line in lines.take_while(|l| !l.is_empty()) {
        let (start, end) = line.split_once('-').unwrap();
    }

    return (0, 0);
}

fn main() {
    let (example_accessible_rolls_total, example_removed_rolls_total) =
        solve("src/input-example.txt");
    println!(
        "Result total accessible paper rolls example: {}",
        example_accessible_rolls_total
    );
    println!(
        "Result total removed paper rolls example: {}",
        example_removed_rolls_total
    );
    assert_eq!(example_accessible_rolls_total, 13);
    // assert_eq!(example_removed_rolls_total, 43);
    println!();

    // let (actual_accessible_rolls_total, actual_removed_rolls_total) = solve("src/input-actual.txt");
    // println!(
    //     "Result total accessible paper rolls actual: {}",
    //     actual_accessible_rolls_total
    // );
    // println!(
    //     "Result total removed paper rolls actual: {}",
    //     actual_removed_rolls_total
    // );
    // assert_eq!(actual_accessible_rolls_total, 1543);
    // assert_eq!(actual_removed_rolls_total, 9038);
    // println!();

    println!("Done");
}
