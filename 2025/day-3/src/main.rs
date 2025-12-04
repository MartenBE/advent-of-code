use std::fs;
use itertools::Itertools;

fn find_max_joltage_n_batteries(battery_bank: &str, amount_on: usize) -> u64 {
    let chars: Vec<char> = battery_bank.chars().collect();
    let mut max_joltage = 0;

    // According to documentation: If the adapted iterator is deterministic, this
    // iterator adapter yields items in a reliable order. This is important to keep
    // the order of the batteries consistent.
    for combination in (0..chars.len()).combinations(amount_on) {
        let joltage_str: String = combination.iter().map(|&i| chars[i]).collect();
        let joltage: u64 = joltage_str.parse().unwrap();
        max_joltage = max_joltage.max(joltage);
    }

    max_joltage
}

fn find_max_joltage_2_batteries(battery_bank: &str) -> u32 {
    let mut max_joltage = 0;
    let chars: Vec<char> = battery_bank.chars().collect();

    for i in 0..battery_bank.len() {
        for j in (i + 1)..battery_bank.len() {
            let joltage: u32 = format!("{}{}", chars[i], chars[j]).parse().unwrap();
            max_joltage = max_joltage.max(joltage);
        }
    }

    return max_joltage;
}

fn solve(filename: &str) -> (u32, u64) {
    let contents = fs::read_to_string(filename).expect("Can't read input file");
    let trimmed_contents = contents.trim_end();

    let mut total_max_joltage_2_batteries: u32 = 0;
    let mut total_max_joltage_n_batteries: u64 = 0;
    for line in trimmed_contents.lines() {
        total_max_joltage_2_batteries += find_max_joltage_2_batteries(line);
        total_max_joltage_n_batteries += find_max_joltage_n_batteries(line, 12);
    }

    return (total_max_joltage_2_batteries, total_max_joltage_n_batteries);
}

fn main() {
    let (example_total_max_joltage_2_batteries, example_total_max_joltage_n_batteries) = solve("src/input-example.txt");
    println!(
        "Result total max joltage 2 batteries example: {}",
        example_total_max_joltage_2_batteries
    );
    println!(
        "Result total max joltage n batteries example: {}",
        example_total_max_joltage_n_batteries
    );
    println!();

    let (actual_total_max_joltage_2_batteries, actual_total_max_joltage_n_batteries) = solve("src/input-actual.txt");
    println!(
        "Result total max joltage 2 batteries actual: {}",
        actual_total_max_joltage_2_batteries
    );
    println!(
        "Result total max joltage n batteries actual: {}",
        actual_total_max_joltage_n_batteries
    );

    println!("Done");
}
