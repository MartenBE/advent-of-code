use aoc::result_printer::print_results;
use itertools::Itertools;
use regex::Regex;
use std::collections::HashSet;

const ACTUAL: &str = include_str!("../input/actual.txt").trim_ascii_end();

fn unique_characters(barcode: &str) -> HashSet<char> {
    let mut set: HashSet<char> = HashSet::new();

    for c in barcode.chars() {
        set.insert(c);
    }

    set
}

fn shortest_instruction_length(barcode: &str) -> usize {
    if barcode.chars().all(|c| c == '?') {
        return 1;
    }

    let unique_chars = unique_characters(barcode);
    let re = Regex::new(&barcode.replace("?", ".")).unwrap();

    for instruction_length in 1..=barcode.len() {
        let possible_instructions = unique_chars
            .iter()
            .permutations(instruction_length)
            .map(|c| c.into_iter().collect::<String>());
        for possible_instruction in possible_instructions {
            if re.is_match(&possible_instruction) {
                return instruction_length;
            }
        }
    }

    0
}

fn main() {
    print_results(|| 0, || 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(true, true);
    }

    #[test]
    fn actual_1() {}

    #[test]
    fn example_2() {}

    #[test]
    fn actual_2() {}
}
