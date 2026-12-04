use aoc::result_printer::print_results;
use std::collections::HashMap;

const ACTUAL: &str = include_str!("../input/actual.txt").trim_ascii_end();
const WAYPOINTS: &str = "roygbv";
const SEARCHSPACE: &str = "roygbvroygbv";

fn amount_steps(position: usize, next_waypoint: char) -> usize {
    SEARCHSPACE[(position + 1)..].find(next_waypoint).unwrap() + 1
}

fn travel_distance(program: &str) -> usize {
    let mut position = 0;
    let mut total_steps = 0;

    for c in program.chars() {
        let steps = amount_steps(position, c);
        total_steps += steps;
        position = (position + steps) % WAYPOINTS.len();
    }

    total_steps
}

fn shortest_travel_distance(program: &str) -> usize {
    let mut position = 0;
    let mut total_steps = 0;
    let mut frequencies: HashMap<char, usize> = HashMap::new();

    for c in program.chars() {
        frequencies.entry(c).and_modify(|f| *f += 1).or_insert(1);
    }

    while !frequencies.is_empty() {
        let mut char_with_largest_distance = *frequencies.keys().next().unwrap();
        let mut max_steps = amount_steps(position, char_with_largest_distance);

        for c in frequencies.keys() {
            let steps = amount_steps(position, *c);
            if steps > max_steps {
                char_with_largest_distance = *c;
                max_steps = steps;
            }
        }

        let frequency = frequencies.remove(&char_with_largest_distance).unwrap();
        total_steps += frequency * max_steps;
        position = (position + max_steps) % WAYPOINTS.len();
    }

    total_steps
}

fn main() {
    print_results((travel_distance(ACTUAL), shortest_travel_distance(ACTUAL)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(travel_distance("roygbv"), 11);
        assert_eq!(travel_distance("vbgyor"), 30);
        assert_eq!(travel_distance("vvvvvv"), 35);
    }

    #[test]
    fn actual_1() {
        assert_eq!(travel_distance(ACTUAL), 3883);
    }

    #[test]
    fn example_2() {
        // assert_eq!(shortest_travel_distance("vrvbvg"), 33);
        assert_eq!(shortest_travel_distance("groovyyoyo"), 11);
        assert_eq!(shortest_travel_distance("roygbvroygbvroygbv"), 11);
    }

    // #[test]
    // fn actual_2() {
    //     assert_eq!(product_of_least_common_ids(ACTUAL), 136246968);
    // }
}
