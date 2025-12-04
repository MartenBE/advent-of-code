use divisors_fixed::Divisors;
use std::fs;

fn is_multiple_repeated_digit_sequence(number: u64) -> bool {
    let number_text: String = number.to_string();
    let chars: Vec<char> = number_text.chars().collect();
    let divisors = number_text.len().divisors_unordered();

    for divisor in divisors {
        // Divisor == 1 will always give true.
        if divisor > 1 {
            let chunk_size = number_text.len() / divisor;
            let mut chunks_iter = chars.chunks(chunk_size);

            if let Some(first_chunk) = chunks_iter.next() {
                if chunks_iter.all(|chunk| chunk == first_chunk) {
                    return true;
                }
            }
        }
    }

    return false;
}

fn is_twice_repeated_digit_sequence(number: u64) -> bool {
    let number_text: String = number.to_string();
    let mid_index: usize = number_text.len() / 2;

    if number_text.len() % 2 != 0 {
        return false;
    }

    for i in 0..mid_index {
        if number_text.chars().nth(i) != number_text.chars().nth(i + mid_index) {
            return false;
        }
    }

    return true;
}

fn calculate_sum(first_id: &str, last_id: &str) -> (u64, u64) {
    let start: u64 = first_id.parse().unwrap();
    let end: u64 = last_id.parse().unwrap();

    let mut sum_repeated_twice: u64 = 0;
    let mut sum_repeated_multiple_times: u64 = 0;
    for i in start..=end {
        if is_twice_repeated_digit_sequence(i) {
            sum_repeated_twice += i;
        }

        if is_multiple_repeated_digit_sequence(i) {
            sum_repeated_multiple_times += i;
        }
    }

    return (sum_repeated_twice, sum_repeated_multiple_times);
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

    return (total_sum_repeated_twice, total_sum_repeated_multiple_times);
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
    println!();

    println!("Done");
}
