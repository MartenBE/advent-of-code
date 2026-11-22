use aoc::result_printer::print_result_actual_only;
use std::collections::HashSet;

const ACTUAL: &str = include_str!("../input/actual.txt").trim_ascii_end();

fn houses_visited(directions: &str) -> usize {
    let mut visits: HashSet<(i32, i32)> = HashSet::new();

    let mut x: i32 = 0;
    let mut y: i32 = 0;
    visits.insert((x, y));

    for c in directions.chars() {
        match c {
            '^' => y += 1,
            'v' => y -= 1,
            '>' => x += 1,
            '<' => x -= 1,
            _ => panic!("Unexpected character in directions: {c:?}"),
        }

        visits.insert((x, y));
    }

    visits.len()
}

fn houses_visited_with_robosanta(directions: &str) -> usize {
    let mut visits: HashSet<(i32, i32)> = HashSet::new();

    let mut santa_x: i32 = 0;
    let mut santa_y: i32 = 0;
    let mut robosanta_x: i32 = 0;
    let mut robosanta_y: i32 = 0;

    visits.insert((santa_x, santa_y));
    visits.insert((robosanta_x, robosanta_y));

    for (i, c) in directions.chars().enumerate() {
        if i % 2 == 0 {
            match c {
                '^' => santa_y += 1,
                'v' => santa_y -= 1,
                '>' => santa_x += 1,
                '<' => santa_x -= 1,
                _ => panic!("Unexpected character in directions: {c:?}"),
            }

            visits.insert((santa_x, santa_y));
        } else {
            match c {
                '^' => robosanta_y += 1,
                'v' => robosanta_y -= 1,
                '>' => robosanta_x += 1,
                '<' => robosanta_x -= 1,
                _ => panic!("Unexpected character in directions: {c:?}"),
            }

            visits.insert((robosanta_x, robosanta_y));
        }
    }

    visits.len()
}

fn main() {
    print_result_actual_only((
        houses_visited(ACTUAL),
        houses_visited_with_robosanta(ACTUAL),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(houses_visited(">"), 2);
        assert_eq!(houses_visited("^>v<"), 4);
        assert_eq!(houses_visited("^v^v^v^v^v"), 2);
    }

    #[test]
    fn actual_1() {
        assert_eq!(houses_visited(ACTUAL), 2592);
    }

    #[test]
    fn example_2() {
        assert_eq!(houses_visited_with_robosanta("^v"), 3);
        assert_eq!(houses_visited_with_robosanta("^>v<"), 3);
        assert_eq!(houses_visited_with_robosanta("^v^v^v^v^v"), 11);
    }

    #[test]
    fn actual_2() {
        assert_eq!(houses_visited_with_robosanta(ACTUAL), 2360);
    }
}
