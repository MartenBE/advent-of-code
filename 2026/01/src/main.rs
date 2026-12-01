use aoc::result_printer::print_result_actual_only;
use std::collections::HashMap;

const ACTUAL: &str = include_str!("../input/actual.txt").trim_ascii_end();

fn ids_by_frequency(ids: &str) -> Vec<(u64, u64)> {
    let mut frequencies: HashMap<u64, u64> = HashMap::new();

    for id_str in ids.lines() {
        let id = id_str.parse::<u64>().unwrap();

        frequencies.entry(id).and_modify(|f| *f += 1).or_insert(1);
    }

    let mut sorted_frequencies = frequencies.into_iter().collect::<Vec<_>>();
    sorted_frequencies.sort_by_key(|&(_, f)| f);

    sorted_frequencies
}

fn product_of_most_common_ids(ids: &str) -> u64 {
    ids_by_frequency(ids)
        .iter()
        .rev()
        .take(3)
        .map(|&(id, _)| id)
        .product()
}

fn product_of_least_common_ids(ids: &str) -> u64 {
    ids_by_frequency(ids)
        .iter()
        .take(3)
        .map(|&(id, _)| id)
        .product()
}

fn main() {
    print_result_actual_only((
        product_of_most_common_ids(ACTUAL),
        product_of_least_common_ids(ACTUAL),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../input/example.txt").trim_ascii_end();

    #[test]
    fn example_1() {
        assert_eq!(product_of_most_common_ids(EXAMPLE), 186276);
    }

    #[test]
    fn actual_1() {
        assert_eq!(product_of_most_common_ids(ACTUAL), 239018234);
    }

    #[test]
    fn example_2() {
        assert_eq!(product_of_least_common_ids(EXAMPLE), 193050);
    }

    #[test]
    fn actual_2() {
        assert_eq!(product_of_least_common_ids(ACTUAL), 136246968);
    }
}
