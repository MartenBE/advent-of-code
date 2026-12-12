use aoc::result_printer::print_results;
use divisors_fixed::Divisors;

const ACTUAL: &str = include_str!("../input/actual.txt");

fn is_multiple_repeated_digit_sequence(number_text: &str) -> bool {
    let bytes = number_text.as_bytes();

    for divisor in bytes.len().divisors_unordered() {
        // Divisor == 1 will always give true.
        if divisor > 1 {
            let chunk_size = bytes.len() / divisor;
            let first_chunk = &bytes[0..chunk_size];
            let mut is_equal = true;
            let mut i = 1;

            while i < divisor {
                let start_index = i * chunk_size;
                let end_index = start_index + chunk_size;
                let chunk = &bytes[start_index..end_index];

                if chunk != first_chunk {
                    is_equal = false;
                }

                i += 1;
            }

            if is_equal {
                return true;
            }
        }
    }

    false
}

fn is_twice_repeated_digit_sequence(number_text: &str) -> bool {
    let len: usize = number_text.len();

    if !len.is_multiple_of(2) {
        return false;
    }

    let (left, right) = number_text.split_at(len / 2);
    left == right
}

fn sum_twice_repeated(contents: &str) -> u64 {
    let mut total: u64 = 0;

    for id_range in contents.trim_end().split(',') {
        let (first_id, last_id) = id_range.split_once('-').unwrap();
        let start: u64 = first_id.parse().unwrap();
        let end: u64 = last_id.parse().unwrap();

        for i in start..=end {
            if is_twice_repeated_digit_sequence(&i.to_string()) {
                total += i;
            }
        }
    }

    total
}

fn sum_multiple_repeated(contents: &str) -> u64 {
    let mut total: u64 = 0;

    for id_range in contents.trim_end().split(',') {
        let (first_id, last_id) = id_range.split_once('-').unwrap();
        let start: u64 = first_id.parse().unwrap();
        let end: u64 = last_id.parse().unwrap();

        for i in start..=end {
            if is_multiple_repeated_digit_sequence(&i.to_string()) {
                total += i;
            }
        }
    }

    total
}

fn main() {
    print_results(
        || sum_twice_repeated(ACTUAL),
        || sum_multiple_repeated(ACTUAL),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../input/example.txt");

    #[test]
    fn example_1() {
        assert_eq!(sum_twice_repeated(EXAMPLE), 1227775554);
    }

    #[test]
    fn actual_1() {
        assert_eq!(sum_twice_repeated(ACTUAL), 5398419778);
    }

    #[test]
    fn example_2() {
        assert_eq!(sum_multiple_repeated(EXAMPLE), 4174379265);
    }

    #[test]
    fn actual_2() {
        assert_eq!(sum_multiple_repeated(ACTUAL), 15704845910);
    }
}
