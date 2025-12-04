use std::collections::HashMap;
use std::fs;

fn _find_max_joltage_n_batteries(
    battery_bank: &str,
    amount_on: usize,
    memoization: &mut HashMap<(&str, usize), u64>
) -> u64 {
    if (amount_on == 0 || battery_bank.is_empty() || battery_bank.len() < amount_on) {
        return 0;
    }

    let key = (battery_bank, amount_on);
    if let Some(&cached) = memoization.get(&key) {
        return cached;
    }

    if amount_on == battery_bank.len() {
        let joltage: u64 = battery_bank.parse().unwrap();
        return joltage;
    }

    let (first, last) = battery_bank.split_at(1);
    let current_digit: u64 = first.parse().unwrap();
    let current_max_power = 10u64.pow((amount_on - 1) as u32);

    let max_without_skip = (current_digit * current_max_power) + _find_max_joltage_n_batteries(last, amount_on - 1, memoization);
    let max_with_skip = _find_max_joltage_n_batteries(last, amount_on, memoization);

    let result = max_without_skip.max(max_with_skip);
    memoization.insert(key, result);

    return result;
}

fn find_max_joltage_n_batteries(battery_bank: &str, amount_on: usize) -> u64 {
    let mut memoization: HashMap<(&str, usize), u64> = HashMap::new();
    let max_joltage = _find_max_joltage_n_batteries(battery_bank, amount_on, &mut memoization);
    return max_joltage;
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
    assert_eq!(example_total_max_joltage_2_batteries, 357);
    assert_eq!(example_total_max_joltage_n_batteries, 3121910778619);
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
    assert_eq!(actual_total_max_joltage_2_batteries, 17694);
    assert_eq!(actual_total_max_joltage_n_batteries, 175659236361660);
    println!();

    println!("Done");
}
