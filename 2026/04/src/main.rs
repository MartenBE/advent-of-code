use aoc::result_printer::print_results;
use itertools::Itertools;
use std::collections::HashSet;

const ACTUAL: &str = include_str!("../input/actual.txt").trim_ascii_end();

fn unique_characters(barcode: &str) -> HashSet<char> {
    let mut set: HashSet<char> = HashSet::new();

    for c in barcode.chars() {
        if c != '?' {
            set.insert(c);
        }
    }

    set
}

fn is_instruction_correct(instruction: &str, barcode: &str) -> bool {
    assert!(instruction.len() <= barcode.len());

    instruction
        .chars()
        .cycle()
        .zip(barcode.chars())
        .all(|(i, b)| b == '?' || i == b)
}

fn shortest_instruction_length(barcode: &str) -> usize {
    if barcode.chars().all(|c| c == '?') {
        return 1;
    }

    let unique_chars = unique_characters(barcode);

    for instruction_length in 1..=barcode.len() {
        println!("{}", instruction_length);

        let possible_instructions = std::iter::repeat_n(unique_chars.iter(), instruction_length)
            .multi_cartesian_product()
            .map(|c| c.into_iter().collect::<String>());

        for possible_instruction in possible_instructions {
            if is_instruction_correct(&possible_instruction, barcode) {
                return instruction_length;
            }
        }
    }

    panic!("No shortest instruction found.")
}

fn sum_shortest_instruction_length(barcodes: &str) -> usize {
    barcodes
        .lines()
        .map(|barcode| shortest_instruction_length(barcode))
        .sum()
}

fn main() {
    print_results(|| sum_shortest_instruction_length(ACTUAL), || 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(shortest_instruction_length("rgbrgbrgbr"), 3);
        assert_eq!(shortest_instruction_length("?rv"), 2);
        assert_eq!(shortest_instruction_length("o??v???y"), 5);
        assert_eq!(shortest_instruction_length("??bg?v??"), 4);
        assert_eq!(shortest_instruction_length("??b?????"), 1);
        assert_eq!(shortest_instruction_length("???"), 1);
    }

    #[test]
    fn actual_1() {
        assert_eq!(sum_shortest_instruction_length(ACTUAL), 7947);
    }

    #[test]
    fn example_2() {
        assert_eq!(
            shortest_instruction_length(
                "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
            ),
            1
        );
    }

    #[test]
    fn actual_2() {}
}
