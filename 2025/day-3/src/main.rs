use std::cmp;
use std::fs;

fn find_max_joltage(battery_bank: &str) -> u32 {
    let mut max_joltage = 0;
    let chars: Vec<char> = battery_bank.chars().collect();

    for i in 0..battery_bank.len() {
        for j in (i + 1)..battery_bank.len() {
            let joltage: u32 = format!("{}{}", chars[i], chars[j]).parse().unwrap();
            max_joltage = cmp::max(max_joltage, joltage);
        }
    }

    return max_joltage;
}

fn solve(filename: &str) -> u32 {
    let contents = fs::read_to_string(filename).expect("Can't read input file");
    let trimmed_contents = contents.trim_end();

    let mut total_max_joltage: u32 = 0;
    for line in trimmed_contents.lines() {
        total_max_joltage += find_max_joltage(line);
    }

    return total_max_joltage;
}

fn main() {
    let example_total_max_joltage = solve("src/input-example.txt");
    println!(
        "Result total max joltage example: {}",
        example_total_max_joltage
    );
    println!();

    let actual_total_max_joltage = solve("src/input-actual.txt");
    println!(
        "Result total max joltage actual: {}",
        actual_total_max_joltage
    );
    println!();

    println!("Done");
}
