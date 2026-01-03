use itertools::Itertools;
use regex::Regex;
use std::fs;

fn parse_lights(input: &str) -> u64 {
    let mut lights = 0;

    for (i, c) in input.chars().enumerate() {
        if c == '#' {
            lights |= 1 << i;
        }
    }

    lights
}

fn parse_buttons(input: &str) -> Vec<u64> {
    let set_re = Regex::new(r"\(([\d,]+)\)").unwrap();
    let mut buttons = Vec::new();
    for caps in set_re.captures_iter(input) {
        let mut button = 0u64;

        let inner = &caps[1];
        for number_str in inner.split(',') {
            let number = number_str.parse::<u64>().unwrap();
            button ^= 1 << number;
        }

        buttons.push(button);
    }

    buttons
}

// A^B^A == (A^A)^B == B, so every button only has to be pressed once.
fn min_buttons(lights: u64, buttons: Vec<u64>) -> Vec<u64> {
    if lights == 0 {
        return Vec::new();
    }

    for amount_buttons in 1..=buttons.len() {
        for combination in buttons.iter().combinations(amount_buttons) {
            let mut result = 0;

            for button in &combination {
                result ^= *button;
            }

            if result == lights {
                return combination.into_iter().copied().collect::<Vec<u64>>();
            }
        }
    }

    panic!("No result found");
}

fn solve(filename: &str) -> (u64, u64) {
    let raw_contents = fs::read_to_string(filename).expect("Can't read input file");
    let trimmed_contents = raw_contents.trim_end();

    let mut amount_min_buttons: u64 = 0;
    let input_line_re =
        Regex::new(r"\[(?P<lights>[\.#]+)\] (?P<buttons>.*) \{(?P<weights>[\d+,]+)\}").unwrap();
    for line in trimmed_contents.lines() {
        let caps = input_line_re.captures(line).unwrap();
        let lights = parse_lights(&caps["lights"]);
        let buttons = parse_buttons(&caps["buttons"]);

        let min_buttons = min_buttons(lights, buttons);
        amount_min_buttons += min_buttons.len() as u64;
    }

    (amount_min_buttons, 0)
}

fn main() {
    let (example_amount_button_pushes, example_2) = solve("src/input-example.txt");
    println!(
        "Result amount buttons pushes example: {}",
        example_amount_button_pushes
    );
    assert_eq!(example_amount_button_pushes, 7);
    // println!("Result 2 example: {}", example_2);
    // assert_eq!(example_2, 0);
    println!();

    let (actual_amount_button_pushes, actual_2) = solve("src/input-actual.txt");
    println!(
        "Result amount buttons pushes actual: {}",
        actual_amount_button_pushes
    );
    // assert_eq!(actual_amount_button_pushes, 0);
    // println!("Result 2 actual: {}", actual_2);
    // assert_eq!(actual_2, 0);
    // println!();

    println!("Done");
}
