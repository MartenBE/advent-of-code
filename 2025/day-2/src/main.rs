use std::fs;

fn solve(filename: &str) -> u16 {
    let contents: String = fs::read_to_string(filename).expect("Can't read input file");

    return 0;
}

fn main() {
    let mut sum = solve("src/input-example.txt");
    println!("Result example: {}", sum);

    println!();

    sum = solve("src/input-actual.txt");
    println!("Result actual: {}", sum);

    println!();
    println!("Done");
}

