use aoc::result_printer::print_results;
use itertools::Itertools;
use itertools::repeat_n;
use regex::regex;
use std::collections::HashSet;

const ACTUAL: &str = include_str!("../input/actual.txt").trim_ascii_end();

fn append(current_value: u64, append_value: u64) -> u64 {
    current_value * 10 + append_value
}

fn multiply(current_value: u64, multiply_value: u64) -> u64 {
    current_value * multiply_value
}

fn divide(current_value: u64, divide_value: u64) -> u64 {
    current_value / divide_value
}

fn replace(current_value: u64, old_digit: u64, new_digit: u64) -> u64 {
    current_value
        .to_string()
        .replace(&old_digit.to_string(), &new_digit.to_string())
        .parse()
        .unwrap()
}

fn oct(current_value: u64) -> u64 {
    format!("{current_value:o}").parse().unwrap()
}

fn backspace(current_value: u64) -> u64 {
    current_value / 10
}

fn parse_button(button: &str, current_value: u64) -> u64 {
    let replace_re = regex!(r"^\[(\d+)->(\d)\]$");
    let divide_re = regex!(r"^\[/(\d+)\]$");
    let multiply_re = regex!(r"^\[\*(\d+)\]$");
    let append_re = regex!(r"^\[(\d+)\]$");

    if let Some(captures) = append_re.captures(button) {
        return append(current_value, captures[1].parse().unwrap());
    } else if let Some(captures) = multiply_re.captures(button) {
        return multiply(current_value, captures[1].parse().unwrap());
    } else if let Some(captures) = divide_re.captures(button) {
        return divide(current_value, captures[1].parse().unwrap());
    } else if let Some(captures) = replace_re.captures(button) {
        return replace(
            current_value,
            captures[1].parse().unwrap(),
            captures[2].parse().unwrap(),
        );
    } else if button == "[oct]" {
        return oct(current_value);
    } else if button == "[bksp]" {
        return backspace(current_value);
    } else {
        panic!("Unknown button {}", button);
    }
}

fn sum_at_most_three_buttons(button_sequence: &str) -> u64 {
    let mut possible_numbers: HashSet<u64> = HashSet::new();

    let buttons = button_sequence.split_ascii_whitespace();
    let permutations_with_repetition = repeat_n(buttons, 3).multi_cartesian_product();

    for p in permutations_with_repetition {
        let mut value = 0;

        for b in p {
            value = parse_button(b, value);
        }

        possible_numbers.insert(value);
    }

    possible_numbers.iter().sum()
}

fn sum_buttons_max_four_digits(button_sequence: &str) -> u64 {
    let buttons: Vec<&str> = button_sequence.split_ascii_whitespace().collect();
    let mut possible_numbers: HashSet<u64> = HashSet::new();

    for amount_button_presses in 1..=buttons.len() {
        let permutations_with_repetition =
            repeat_n(&buttons, amount_button_presses).multi_cartesian_product();

        for p in permutations_with_repetition {
            // println!("{:?}", p);

            let mut value = 0;

            for b in p {
                let new_value = parse_button(b, value);

                if new_value < 10_000 {
                    value = new_value;
                }
            }

            possible_numbers.insert(value);

            // println!("{}", value);
        }
    }

    possible_numbers.iter().sum()
}

fn main() {
    print_results(
        || sum_at_most_three_buttons(ACTUAL),
        || sum_buttons_max_four_digits(ACTUAL),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(
            sum_at_most_three_buttons("[9] [*9] [/2] [1->9] [oct] [bksp]"),
            4268
        );
    }

    #[test]
    fn actual_1() {
        assert_eq!(sum_at_most_three_buttons(ACTUAL), 25282);
    }

    #[test]
    fn example_2() {
        assert_eq!(
            sum_buttons_max_four_digits("[9] [*9] [/2] [1->9] [oct] [bksp]"),
            35332674
        );
    }

    // #[test]
    // fn actual_2() {
    // assert_eq!(sum_buttons_max_four_digits(ACTUAL), 0);
    // }
}
