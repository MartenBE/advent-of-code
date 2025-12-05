use std::fs;

fn count_fresh_ids(ranges: &[(u64, u64)], ids: &[u64]) -> u64 {
    let mut count = 0;
    for &id in ids {
        let is_in_range = ranges.iter().any(|&(start, end)| start <= id && id <= end);
        if is_in_range {
            count += 1;
        }
    }

    count
}

fn solve(filename: &str) -> (u64, u64) {
    let raw_contents = fs::read_to_string(filename).expect("Can't read input file");
    let trimmed_contents = raw_contents.trim_end();

    let mut lines = trimmed_contents.lines();
    let mut ranges = Vec::new();

    for line in lines.by_ref().take_while(|l| !l.is_empty()) {
        let (start, end) = line.split_once('-').unwrap();

        let start_num: u64 = start.parse().unwrap();
        let end_num: u64 = end.parse().unwrap();
        ranges.push((start_num, end_num));
    }

    let mut ids = Vec::new();
    for line in lines {
        let number: u64 = line.parse().unwrap();
        ids.push(number);
    }

    let count = count_fresh_ids(&ranges, &ids);

    (count, 0)
}

fn main() {
    let (example_accessible_rolls_total, example_removed_rolls_total) =
        solve("src/input-example.txt");
    println!(
        "Result total accessible paper rolls example: {}",
        example_accessible_rolls_total
    );
    assert_eq!(example_accessible_rolls_total, 3);
    // println!(
    //     "Result total removed paper rolls example: {}",
    //     example_removed_rolls_total
    // );
    // assert_eq!(example_removed_rolls_total, 43);
    println!();

    let (actual_accessible_rolls_total, actual_removed_rolls_total) = solve("src/input-actual.txt");
    println!(
        "Result total accessible paper rolls actual: {}",
        actual_accessible_rolls_total
    );
    assert_eq!(actual_accessible_rolls_total, 638);
    // println!(
    //     "Result total removed paper rolls actual: {}",
    //     actual_removed_rolls_total
    // );
    // assert_eq!(actual_removed_rolls_total, 9038);
    // println!();

    println!("Done");
}
