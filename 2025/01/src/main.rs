mod safe;

const EXAMPLE: &str = include_str!("../input/example.txt");
const ACTUAL: &str = include_str!("../input/actual.txt");

fn solve(contents: &str, size: i16, start: i16) -> (u16, u16) {

    let mut safe = safe::Safe {
        value: start,
        size: size,
    };

    let mut amount_exact_zeroes: u16 = 0;
    let mut amount_passed_zeroes: u16 = 0;

    for line in contents.lines() {
        if !line.is_empty() {
            let direction: char = line[0..1].parse().unwrap();
            let amount: i16 = line[1..].parse().unwrap();

            let current_amount_passed_zeroes = safe.rotate(direction, amount);

            if safe.value == 0 {
                amount_exact_zeroes += 1;
            }

            if current_amount_passed_zeroes > 0 {
                amount_passed_zeroes += current_amount_passed_zeroes;
            }
        }
    }

    (amount_exact_zeroes, amount_passed_zeroes)
}

fn main() {
    let (mut amount_exact_zeroes, mut amount_passed_zeroes) = solve(EXAMPLE, 100, 50);
    println!("Result amount exact zeroes example: {}", amount_exact_zeroes);
    println!("Result amount passed zeroes example: {}", amount_passed_zeroes);

    println!();

    (amount_exact_zeroes, amount_passed_zeroes) = solve(ACTUAL, 100, 50);
    println!("Result amount exact zeroes actual: {}", amount_exact_zeroes);
    println!("Result amount passed zeroes actual: {}", amount_passed_zeroes);

    println!();
    println!("Done");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE, 100, 50), (3, 6));
    }

    #[test]
    fn actual() {
        assert_eq!(solve(ACTUAL, 100, 50), (1141, 6634));
    }
}
