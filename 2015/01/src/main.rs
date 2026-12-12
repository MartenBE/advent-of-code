use aoc::result_printer::print_results;

const ACTUAL: &str = include_str!("../input/actual.txt").trim_ascii_end();

fn determine_basement_index(directions: &str) -> i32 {
    let mut floor: i32 = 0;

    for (i, c) in directions.chars().enumerate() {
        match c {
            '(' => floor += 1,
            ')' => floor -= 1,
            _ => panic!("unexpected character: {c:?}"),
        }

        if floor == -1 {
            return (i + 1) as i32;
        }
    }

    panic!("The basement has never been entered.");
}

fn determine_floor(directions: &str) -> i32 {
    let mut floor: i32 = 0;

    for c in directions.chars() {
        match c {
            '(' => floor += 1,
            ')' => floor -= 1,
            _ => panic!("unexpected character: {c:?}"),
        }
    }

    floor
}

fn main() {
    print_results(
        || determine_floor(ACTUAL),
        || determine_basement_index(ACTUAL),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(determine_floor("(())"), 0);
        assert_eq!(determine_floor("()()"), 0);
        assert_eq!(determine_floor("((("), 3);
        assert_eq!(determine_floor("(()(()("), 3);
        assert_eq!(determine_floor("))((((("), 3);
        assert_eq!(determine_floor("())"), -1);
        assert_eq!(determine_floor("))("), -1);
        assert_eq!(determine_floor(")))"), -3);
        assert_eq!(determine_floor(")())())"), -3);
    }

    #[test]
    fn actual_1() {
        assert_eq!(determine_floor(ACTUAL), 232);
    }

    #[test]
    fn example_2() {
        assert_eq!(determine_basement_index(")"), 1);
        assert_eq!(determine_basement_index("()())"), 5);
    }

    #[test]
    fn actual_2() {
        assert_eq!(determine_basement_index(ACTUAL), 1783);
    }
}
