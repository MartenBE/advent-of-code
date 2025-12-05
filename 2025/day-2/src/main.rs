use divisors_fixed::Divisors;
use std::fs;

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

    if len % 2 != 0 {
        return false;
    }

    let (left, right) = number_text.split_at(len / 2);
    left == right
}

fn calculate_sum(first_id: &str, last_id: &str) -> (u64, u64) {
    let start: u64 = first_id.parse().unwrap();
    let end: u64 = last_id.parse().unwrap();

    let mut sum_repeated_twice: u64 = 0;
    let mut sum_repeated_multiple_times: u64 = 0;
    for i in start..=end {
        let number_text = i.to_string();

        if is_twice_repeated_digit_sequence(&number_text) {
            sum_repeated_twice += i;
        }

        if is_multiple_repeated_digit_sequence(&number_text) {
            sum_repeated_multiple_times += i;
        }
    }

    (sum_repeated_twice, sum_repeated_multiple_times)
}

fn solve(filename: &str) -> (u64, u64) {
    let contents = fs::read_to_string(filename).expect("Can't read input file");
    let trimmed_contents = contents.trim_end();

    let mut total_sum_repeated_twice: u64 = 0;
    let mut total_sum_repeated_multiple_times: u64 = 0;
    for id_range in trimmed_contents.split(',') {
        let (first_id, last_id) = id_range.split_once('-').unwrap();
        let (sum_repeated_twice, sum_repeated_multiple_times) = calculate_sum(first_id, last_id);
        total_sum_repeated_twice += sum_repeated_twice;
        total_sum_repeated_multiple_times += sum_repeated_multiple_times;
    }

    (total_sum_repeated_twice, total_sum_repeated_multiple_times)
}

fn main() {
    let (example_sum_repeated_twice, example_sum_repeated_multiple_times) =
        solve("src/input-example.txt");
    println!(
        "Result twice repeated example: {}",
        example_sum_repeated_twice
    );
    println!(
        "Result multiple repeated example: {}",
        example_sum_repeated_multiple_times
    );
    assert_eq!(example_sum_repeated_twice, 1227775554);
    assert_eq!(example_sum_repeated_multiple_times, 4174379265);
    println!();

    let (actual_sum_repeated_twice, actual_sum_repeated_multiple_times) =
        solve("src/input-actual.txt");
    println!(
        "Result twice repeated example: {}",
        actual_sum_repeated_twice
    );
    println!(
        "Result multiple repeated example: {}",
        actual_sum_repeated_multiple_times
    );
    assert_eq!(actual_sum_repeated_twice, 5398419778);
    assert_eq!(actual_sum_repeated_multiple_times, 15704845910);
    println!();

    println!("Done");
}
