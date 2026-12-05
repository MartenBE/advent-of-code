use aoc::result_printer::print_results;
use std::collections::HashMap;

const ACTUAL: &str = include_str!("../input/actual.txt");

fn _compute_max_number_with_n_digits<'a>(
    digit_string: &'a str,
    n: usize,
    cache: &mut HashMap<(&'a str, usize), u64>,
) -> u64 {
    if n == 0 || digit_string.is_empty() || digit_string.len() < n {
        return 0;
    }

    let cache_key = (digit_string, n);
    if let Some(&cached_value) = cache.get(&cache_key) {
        return cached_value;
    }

    // We must take all remaining digits, so we can just parse them.
    if n == digit_string.len() {
        return digit_string.parse().unwrap();
    }

    let (first_digit_str, remaining_digits) = digit_string.split_at(1);
    let first_digit: u64 = first_digit_str.parse().unwrap();
    let positional_multiplier = 10u64.pow((n - 1) as u32);

    // Option 1: take first digit.
    let take_first = (first_digit * positional_multiplier)
        + _compute_max_number_with_n_digits(remaining_digits, n - 1, cache);

    // Option 2: skip first digit.
    let skip_first = _compute_max_number_with_n_digits(remaining_digits, n, cache);

    let best = take_first.max(skip_first);
    cache.insert(cache_key, best);

    best
}

fn compute_max_number_with_n_digits(digit_string: &str, n: usize) -> u64 {
    let mut cache: HashMap<(&str, usize), u64> = HashMap::new();
    _compute_max_number_with_n_digits(digit_string, n, &mut cache)
}

fn compute_max_two_digit_number(digit_string: &str) -> u32 {
    let mut best_value = 0;
    let characters: Vec<char> = digit_string.chars().collect();

    for i in 0..characters.len() {
        for j in (i + 1)..characters.len() {
            let num: u32 = format!("{}{}", characters[i], characters[j])
                .parse()
                .unwrap();
            best_value = best_value.max(num);
        }
    }

    best_value
}

fn total_two_digit_max(contents: &str) -> u32 {
    contents
        .trim_end()
        .lines()
        .map(compute_max_two_digit_number)
        .sum()
}

fn total_twelve_digit_max(contents: &str) -> u64 {
    contents
        .trim_end()
        .lines()
        .map(|line| compute_max_number_with_n_digits(line, 12))
        .sum()
}

fn main() {
    print_results(
        || total_two_digit_max(ACTUAL),
        || total_twelve_digit_max(ACTUAL),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../input/example.txt");

    #[test]
    fn example_1() {
        assert_eq!(total_two_digit_max(EXAMPLE), 357);
    }

    #[test]
    fn actual_1() {
        assert_eq!(total_two_digit_max(ACTUAL), 17694);
    }

    #[test]
    fn example_2() {
        assert_eq!(total_twelve_digit_max(EXAMPLE), 3121910778619);
    }

    #[test]
    fn actual_2() {
        assert_eq!(total_twelve_digit_max(ACTUAL), 175659236361660);
    }
}
