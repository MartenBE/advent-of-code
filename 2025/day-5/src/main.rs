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

fn merge_intervals(ranges: &[(u64, u64)]) -> Vec<(u64, u64)> {
    let mut sorted_ranges = ranges.to_vec();
    sorted_ranges.sort_by_key(|&(start, _)| start);

    let mut merged_intervals: Vec<(u64, u64)> = Vec::new();
    for (start, end) in sorted_ranges.iter() {
        if let Some((_, previous_end)) = merged_intervals.last_mut() {
            if *previous_end >= *start {
                *previous_end = (*previous_end).max(*end);
            } else {
                merged_intervals.push((*start, *end));
            }
        } else {
            merged_intervals.push((*start, *end));
        }
    }

    merged_intervals
}

fn max_count_fresh_ids(ranges: &[(u64, u64)]) -> u64 {
    let merged_intervals = merge_intervals(ranges);

    let mut max_count = 0;
    for (start, end) in merged_intervals {
        max_count += (end - start) + 1;
    }

    max_count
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
    let max_count = max_count_fresh_ids(&ranges);

    (count, max_count)
}

fn main() {
    let (example_accessible_rolls_total, example_removed_rolls_total) =
        solve("src/input-example.txt");
    println!(
        "Result total accessible paper rolls example: {}",
        example_accessible_rolls_total
    );
    assert_eq!(example_accessible_rolls_total, 3);
    println!(
        "Result total removed paper rolls example: {}",
        example_removed_rolls_total
    );
    assert_eq!(example_removed_rolls_total, 14);
    println!();

    let (actual_accessible_rolls_total, actual_removed_rolls_total) = solve("src/input-actual.txt");
    println!(
        "Result total accessible paper rolls actual: {}",
        actual_accessible_rolls_total
    );
    assert_eq!(actual_accessible_rolls_total, 638);
    println!(
        "Result total removed paper rolls actual: {}",
        actual_removed_rolls_total
    );
    assert_eq!(actual_removed_rolls_total, 352946349407338);
    println!();

    println!("Done");
}
