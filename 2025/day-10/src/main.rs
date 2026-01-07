use good_lp::Expression;
use good_lp::ProblemVariables;
use good_lp::Solution;
use good_lp::SolverModel;
use good_lp::Variable;
use good_lp::solvers::scip::scip;
use good_lp::variable;
use itertools::Itertools;
use regex::Regex;
use std::fs;
use std::panic;

fn parse_lights(input: &str) -> u64 {
    let mut lights = 0;

    for (i, c) in input.chars().enumerate() {
        if c == '#' {
            lights |= 1 << i;
        }
    }

    lights
}

fn parse_buttons(input: &str) -> Vec<Vec<u64>> {
    let set_re = Regex::new(r"\(([\d,]+)\)").unwrap();
    let mut buttons = Vec::new();
    for caps in set_re.captures_iter(input) {
        let mut lights = Vec::new();

        for lights_str in caps[1].split(',') {
            let light: u64 = lights_str.parse().unwrap();
            lights.push(light);
        }

        buttons.push(lights);
    }

    buttons
}

fn parse_joltage(input: &str) -> Vec<u64> {
    let mut joltage_values = Vec::new();

    for joltage_str in input.split(',') {
        let joltage: u64 = joltage_str.parse().unwrap();
        joltage_values.push(joltage);
    }

    joltage_values
}

// A^B^A == (A^A)^B == B, so every button has to be pressed only once.
fn min_buttons_lights(lights: u64, buttons: &[Vec<u64>]) -> u64 {
    if lights == 0 {
        return 0;
    }

    let mut buttons_xor_values: Vec<u64> = Vec::new();

    for button in buttons {
        let mut button_xor_value = 0u64;
        for light in button {
            button_xor_value ^= 1 << light;
        }
        buttons_xor_values.push(button_xor_value);
    }

    for amount_buttons in 1..=buttons_xor_values.len() {
        for combination in buttons_xor_values.iter().combinations(amount_buttons) {
            let mut result = 0;

            for button in &combination {
                result ^= *button;
            }

            if result == lights {
                return amount_buttons as u64;
            }
        }
    }

    panic!("No result found");
}

// E.g. `[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}`
// The order of buttons doesn't really matter.
//
// Let's define variables for the amount of times each button is pressed:
// x_0 = amount of (3) pressed.
// x_1 = amount of (1,3) pressed.
// x_2 = amount of (2) pressed.
// x_3 = amount of (2,3) pressed.
// x_4 = amount of (0,2) pressed.
// x_5 = amount of (0,1) pressed.
//
// The objective is to minimize the amount of button presses, which is the sum of all variables:
// cost = x_0 + x_1 + x_2 + x_3 + x_4 + x_5
//
// We can write this as a linear problem:
// 0*x_0 + 0*x_1 + 0*x_2 + 0*x_3 + 1*x_4 + 1*x_5 = 3
// 0*x_0 + 1*x_1 + 0*x_2 + 0*x_3 + 0*x_4 + 1*x_5 = 5
// 0*x_0 + 0*x_1 + 1*x_2 + 1*x_3 + 1*x_4 + 0*x_5 = 4
// 1*x_0 + 1*x_1 + 0*x_2 + 1*x_3 + 0*x_4 + 0*x_5 = 7

// The constraints are that all x_i >= 0 and integer.
//
fn min_buttons_joltage(buttons: &[Vec<u64>], joltages: &[u64]) -> u64 {
    let mut vars = ProblemVariables::new();

    let mut x: Vec<Variable> = Vec::with_capacity(buttons.len());
    for _ in 0..buttons.len() {
        x.push(vars.add(variable().min(0).integer()));
    }

    let objective: Expression = x.iter().sum();
    let mut model = vars.minimise(objective).using(scip);

    for (joltage_index, joltage) in joltages.iter().enumerate() {
        let joltage_index = joltage_index as u64;
        let mut lhs: Expression = Expression::from(0);
        for (button_index, button) in buttons.iter().enumerate() {
            if button.contains(&joltage_index) {
                lhs = lhs + x[button_index];
            }
        }

        model = model.with(lhs.eq(*joltage as f64));
    }

    let solution = model.solve().unwrap();
    let amount_buttons_pressed = x.iter().map(|&v| solution.value(v) as u64).sum();

    amount_buttons_pressed
}

fn solve(filename: &str) -> (u64, u64) {
    let raw_contents = fs::read_to_string(filename).expect("Can't read input file");
    let trimmed_contents = raw_contents.trim_end();

    let mut total_amount_min_buttons_lights: u64 = 0;
    let mut total_amount_min_buttons_joltage: u64 = 0;
    let input_line_re =
        Regex::new(r"\[(?P<lights>[\.#]+)\] (?P<buttons>.*) \{(?P<joltage>[\d+,]+)\}").unwrap();
    for line in trimmed_contents.lines() {
        let caps = input_line_re.captures(line).unwrap();
        let lights = parse_lights(&caps["lights"]);
        let buttons = parse_buttons(&caps["buttons"]);
        let joltage = parse_joltage(&caps["joltage"]);
        // dbg!(&lights, &buttons, &joltage);

        total_amount_min_buttons_lights += min_buttons_lights(lights, &buttons);
        total_amount_min_buttons_joltage += min_buttons_joltage(&buttons, &joltage);
    }

    (
        total_amount_min_buttons_lights,
        total_amount_min_buttons_joltage,
    )
}

fn main() {
    let (example_amount_button_pushes_lights, example_amount_button_pushes_joltage) =
        solve("src/input-example.txt");
    println!(
        "Result amount buttons pushes for lights example: {}",
        example_amount_button_pushes_lights
    );
    assert_eq!(example_amount_button_pushes_lights, 7);
    println!(
        "Result amount buttons pushes for joltage example: {}",
        example_amount_button_pushes_joltage
    );
    assert_eq!(example_amount_button_pushes_joltage, 33);
    println!();

    let (actual_amount_button_pushes_lights, actual_amount_button_pushes_joltage) =
        solve("src/input-actual.txt");
    println!(
        "Result amount buttons pushes for lights actual: {}",
        actual_amount_button_pushes_lights
    );
    assert_eq!(actual_amount_button_pushes_lights, 550);
    println!(
        "Result amount buttons pushes for joltage actual: {}",
        actual_amount_button_pushes_joltage
    );
    assert_eq!(actual_amount_button_pushes_joltage, 20042);
    println!();

    println!("Done");
}
