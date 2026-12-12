use aoc::result_printer::print_results;
use std::collections::HashMap;

const ACTUAL: &str = include_str!("../input/actual.txt").trim_ascii_end();
const COLORS: &str = "roygbv";

fn distance_to(position: usize, next_color: char) -> usize {
    // First attempt by myself (works).
    //
    // COLORS.repeat(2)[(position + 1)..].find(next_color).unwrap() + 1;

    // Second attempt after hint from LLM for optimization.
    let mut target = COLORS.find(next_color).unwrap();
    if target <= position {
        target += COLORS.len();
    }

    target - position
}

fn travel_distance(program: &str) -> usize {
    let mut position = 0;
    let mut total_distance = 0;

    for color in program.chars() {
        let distance = distance_to(position, color);
        total_distance += distance;
        position = (position + distance) % COLORS.len();
    }

    total_distance
}

fn largest_travel_distance(program: &str) -> usize {
    let mut position = 0;
    let mut total_distance = 0;
    let mut counts: HashMap<char, usize> = HashMap::new();

    for color in program.chars() {
        counts
            .entry(color)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    while !counts.is_empty() {
        let (farthest_color, distance) = counts
            .keys()
            .map(|&color| (color, distance_to(position, color)))
            .max_by_key(|&(_, distance)| distance)
            .unwrap();

        let count = counts.remove(&farthest_color).unwrap();
        // steps to the letter + loops to the next same letter if present
        total_distance += distance + (count - 1) * COLORS.len();
        position = (position + distance) % COLORS.len();
    }

    total_distance
}

fn main() {
    print_results(
        || travel_distance(ACTUAL),
        || largest_travel_distance(ACTUAL),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(travel_distance("obbvb"), 16);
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
        assert_eq!(largest_travel_distance("rybryb"), 32);
        assert_eq!(largest_travel_distance("vrvbvg"), 33);
        assert_eq!(largest_travel_distance("groovyyoyo"), 55);
        assert_eq!(largest_travel_distance("roygbvroygbvroygbv"), 103);
    }

    #[test]
    fn actual_2() {
        assert_eq!(largest_travel_distance(ACTUAL), 6367);
    }
}
