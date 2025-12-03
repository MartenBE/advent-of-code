use std::fs;

fn is_repeated_digit_sequence(number: u64) -> bool {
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

fn calculate_sum(first_id: &str, last_id: &str) -> u64 {
    let start: u64 = first_id.parse().unwrap();
    let end: u64 = last_id.parse().unwrap();

    let mut sum: u64 = 0;
    for i in start..=end {
        if is_repeated_digit_sequence(i) {
            sum += i;
        }
    }

    return sum;
}

fn solve(filename: &str) -> u64 {
    let contents = fs::read_to_string(filename).expect("Can't read input file");
    let trimmed_contents = contents.trim_end();

    let mut total_sum: u64 = 0;
    for id_range in trimmed_contents.split(',') {
        let (first_id, last_id) = id_range.split_once('-').unwrap();
        total_sum += calculate_sum(first_id, last_id);
    }

    return total_sum;
}

fn main() {
    let example_sum = solve("src/input-example.txt");
    println!("Result example: {}", example_sum);
    println!();

    let actual_sum = solve("src/input-actual.txt");
    println!("Result actual: {}", actual_sum);
    println!();

    println!("Done");
}
