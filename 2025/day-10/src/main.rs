use itertools::Itertools;
use regex::Regex;
use std::{
    collections::{HashSet, VecDeque},
    fs, panic,
};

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
fn min_buttons_lights(lights: u64, buttons: &Vec<Vec<u64>>) -> u64 {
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

fn min_buttons_joltage(buttons: &Vec<Vec<u64>>, target: &Vec<u64>) -> u64 {
    #[derive(Clone)]
    struct Node {
        steps: u64,
        joltage: Vec<u64>,
        id: usize,
    }

    let n = target.len();
    let base: Vec<usize> = target.iter().map(|&t| (t as usize) + 1).collect();

    // multipliers for mixed-radix encoding
    let mut mul: Vec<usize> = vec![1; n];
    for i in 1..n {
        mul[i] = mul[i - 1] * base[i - 1];
    }

    let total_states = mul[n - 1] * base[n - 1];
    let mut visited = vec![false; total_states];

    // preconvert button indices to usize for speed
    let buttons_usize: Vec<Vec<usize>> = buttons
        .iter()
        .map(|b| b.iter().map(|&x| x as usize).collect())
        .collect();

    let start = vec![0u64; n];
    let start_id = 0usize;

    let mut queue: VecDeque<Node> = VecDeque::new();
    queue.push_back(Node {
        steps: 0,
        joltage: start,
        id: start_id,
    });
    visited[start_id] = true;

    while let Some(node) = queue.pop_front() {
        if node.joltage == *target {
            return node.steps;
        }

        for button in &buttons_usize {
            let mut next = node.joltage.clone();
            let mut next_id = node.id;

            // apply button and update id incrementally
            let mut too_large = false;

            for &idx in button {
                next[idx] += 1;

                // if we exceed target, mark too_large (still no continue/break)
                if next[idx] > target[idx] {
                    too_large = true;
                }

                // id increases by mul[idx] for each +1 at idx
                next_id += mul[idx];
            }

            let can_enqueue = !too_large && !visited[next_id];
            if can_enqueue {
                visited[next_id] = true;
                queue.push_back(Node {
                    steps: node.steps + 1,
                    joltage: next,
                    id: next_id,
                });
            }
        }
    }

    panic!("No buttons order found for joltage.");
}

// fn min_buttons_joltage(buttons: &Vec<Vec<u64>>, joltage: &Vec<u64>) -> u64 {
//     #[derive(Debug)]
//     struct Calculation {
//         steps: u64,
//         current_joltage: Vec<u64>,
//     }
//
//     let mut queue: VecDeque<Calculation> = VecDeque::new();
//     let mut visited: HashSet<Vec<u64>> = HashSet::new();
//
//     let start_joltage: Vec<u64> = vec![0; joltage.len()];
//     queue.push_back(Calculation {
//         steps: 0,
//         current_joltage: start_joltage.clone(),
//     });
//     visited.insert(start_joltage);
//
//     while !queue.is_empty() {
//         let calculation = queue.pop_front().unwrap();
//
//         if calculation.current_joltage == *joltage {
//             return calculation.steps;
//         }
//
//         for button in buttons {
//             let mut new_joltage = calculation.current_joltage.clone();
//             for i in button {
//                 new_joltage[*i as usize] += 1;
//             }
//
//             let is_new_joltage_too_large =
//                 new_joltage.iter().zip(joltage.iter()).any(|(a, b)| a > b);
//
//             if !visited.contains(&new_joltage) && !is_new_joltage_too_large {
//                 queue.push_back(Calculation {
//                     steps: calculation.steps + 1,
//                     current_joltage: new_joltage.clone(),
//                 });
//
//                 visited.insert(new_joltage);
//             }
//         }
//     }
//
//     panic!("No buttons order found for joltage.");
// }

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
    // assert_eq!(example_amount_button_pushes_lights, 7);
    println!(
        "Result amount buttons pushes for joltage example: {}",
        example_amount_button_pushes_joltage
    );
    // assert_eq!(example_amount_button_pushes_joltage, 33);
    println!();

    let (actual_amount_button_pushes_lights, actual_amount_button_pushes_joltage) =
        solve("src/input-actual.txt");
    println!(
        "Result amount buttons pushes for lights actual: {}",
        actual_amount_button_pushes_lights
    );
    // assert_eq!(actual_amount_button_pushes_lights, 550);
    // println!(
    //     "Result amount buttons pushes for joltage actual: {}",
    //     actual_amount_button_pushes_joltage
    // );
    // assert_eq!(actual_amount_button_pushes_joltage, 0);
    println!();

    println!("Done");
}
