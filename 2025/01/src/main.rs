mod safe;
use aoc::result_printer::print_results;

const ACTUAL: &str = include_str!("../input/actual.txt");

fn count_exact_zeroes(contents: &str, size: i16, start: i16) -> u16 {
    let mut safe = safe::Safe {
        value: start,
        size: size,
    };

    let mut amount_exact_zeroes: u16 = 0;

    for line in contents.lines() {
        if !line.is_empty() {
            let direction: char = line[0..1].parse().unwrap();
            let amount: i16 = line[1..].parse().unwrap();

            safe.rotate(direction, amount);

            if safe.value == 0 {
                amount_exact_zeroes += 1;
            }
        }
    }

    amount_exact_zeroes
}

fn count_passed_zeroes(contents: &str, size: i16, start: i16) -> u16 {
    let mut safe = safe::Safe {
        value: start,
        size: size,
    };

    let mut amount_passed_zeroes: u16 = 0;

    for line in contents.lines() {
        if !line.is_empty() {
            let direction: char = line[0..1].parse().unwrap();
            let amount: i16 = line[1..].parse().unwrap();

            amount_passed_zeroes += safe.rotate(direction, amount);
        }
    }

    amount_passed_zeroes
}

fn main() {
    print_results(
        || count_exact_zeroes(ACTUAL, 100, 50),
        || count_passed_zeroes(ACTUAL, 100, 50),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../input/example.txt");

    #[test]
    fn example_1() {
        assert_eq!(count_exact_zeroes(EXAMPLE, 100, 50), 3);
    }

    #[test]
    fn actual_1() {
        assert_eq!(count_exact_zeroes(ACTUAL, 100, 50), 1141);
    }

    #[test]
    fn example_2() {
        assert_eq!(count_passed_zeroes(EXAMPLE, 100, 50), 6);
    }

    #[test]
    fn actual_2() {
        assert_eq!(count_passed_zeroes(ACTUAL, 100, 50), 6634);
    }
}
