use aoc::result_printer::print_results;

const ACTUAL: &str = include_str!("../input/actual.txt");

fn count_fresh_ids_in(ranges: &[(u64, u64)], ids: &[u64]) -> u64 {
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

fn max_count_fresh_ids_in(ranges: &[(u64, u64)]) -> u64 {
    let merged_intervals = merge_intervals(ranges);

    let mut max_count = 0;
    for (start, end) in merged_intervals {
        max_count += (end - start) + 1;
    }

    max_count
}

fn parse_input(contents: &str) -> (Vec<(u64, u64)>, Vec<u64>) {
    let mut lines = contents.trim_end().lines();
    let mut ranges = Vec::new();

    for line in lines.by_ref().take_while(|l| !l.is_empty()) {
        let (start, end) = line.split_once('-').unwrap();

        let start_num: u64 = start.parse().unwrap();
        let end_num: u64 = end.parse().unwrap();
        ranges.push((start_num, end_num));
    }

    let ids = lines.map(|line| line.parse().unwrap()).collect();

    (ranges, ids)
}

fn count_fresh_ids(contents: &str) -> u64 {
    let (ranges, ids) = parse_input(contents);
    count_fresh_ids_in(&ranges, &ids)
}

fn max_count_fresh_ids(contents: &str) -> u64 {
    let (ranges, _) = parse_input(contents);
    max_count_fresh_ids_in(&ranges)
}

fn main() {
    print_results(|| count_fresh_ids(ACTUAL), || max_count_fresh_ids(ACTUAL));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../input/example.txt");

    #[test]
    fn example_1() {
        assert_eq!(count_fresh_ids(EXAMPLE), 3);
    }

    #[test]
    fn actual_1() {
        assert_eq!(count_fresh_ids(ACTUAL), 638);
    }

    #[test]
    fn example_2() {
        assert_eq!(max_count_fresh_ids(EXAMPLE), 14);
    }

    #[test]
    fn actual_2() {
        assert_eq!(max_count_fresh_ids(ACTUAL), 352946349407338);
    }
}
