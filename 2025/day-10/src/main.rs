use regex::Regex;
use std::{collections::HashSet, fs};

fn parse_lights(input: &str) -> u64 {
    let binary_str = input.replace('.', "0").replace('#', "1");
    u64::from_str_radix(&binary_str, 2).unwrap()
}

fn parse_buttons(input: &str) -> HashSet<u64> {
    let set_re = Regex::new(r"\(([\d,]+)\)").unwrap();
    let mut buttons = HashSet::new();
    for caps in set_re.captures_iter(input) {
        let mut button = 0u64;

        let inner = &caps[1];
        for number in inner.split(',') {
            button ^= number.parse::<u64>().unwrap();
        }

        buttons.insert(button);
    }

    buttons
}

fn solve(filename: &str) -> (u64, u64) {
    let raw_contents = fs::read_to_string(filename).expect("Can't read input file");
    let trimmed_contents = raw_contents.trim_end();

    let input_line_re =
        Regex::new(r"\[(?P<lights>[\.|#]+)\] (?P<buttons>.*) \{(?P<weights>[\d+,]+)\}").unwrap();
    for line in trimmed_contents.lines() {
        let caps = input_line_re.captures(line).unwrap();
        let lights = parse_lights(&caps["lights"]);
        let buttons = parse_buttons(&caps["buttons"]);
        // dbg!(line, lights, buttons);
        println!();
    }

    (0, 0)
}

fn main() {
    let (example_amount_button_pushes, example_2) = solve("src/input-example.txt");
    println!("Result amount buttons pushes example: {}", example_amount_button_pushes);
    assert_eq!(example_amount_button_pushes, 7);
    // println!("Result 2 example: {}", example_2);
    // assert_eq!(example_2, 0);
    println!();

    let (actual_amount_button_pushes, actual_2) = solve("src/input-actual.txt");
    // println!("Result amount buttons pushes actual: {}", actual_amount_button_pushes);
    // assert_eq!(actual_amount_button_pushes, 0);
    // println!("Result 2 actual: {}", actual_2);
    // assert_eq!(actual_2, 0);
    // println!();

    println!("Done");
}
