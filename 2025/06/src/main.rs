const EXAMPLE: &str = include_str!("../input/example.txt");
const ACTUAL: &str = include_str!("../input/actual.txt");

fn solve(raw_contents: &str) -> u64 {
    let trimmed_contents = raw_contents.trim_end();

    let lines: Vec<&str> = trimmed_contents.lines().collect();
    let amount_rows = lines.len();
    let amount_columns = lines
        .iter()
        .map(|line| line.split_ascii_whitespace().count())
        .max()
        .unwrap_or(0);

    // Column-row layout instead of the usual row-column.
    let mut problems: Vec<Vec<&str>> = vec![vec![""; amount_rows]; amount_columns];

    for (r, line) in lines.iter().enumerate() {
        for (c, cell) in line.split_ascii_whitespace().enumerate() {
            problems[c][r] = cell;
        }
    }

    let mut grand_total = 0;

    for problem in problems {
        let (&operator, values) = problem.split_last().unwrap();
        let nums = values.iter().map(|x| x.parse::<u64>().unwrap());

        let total: u64 = match operator {
            "*" => nums.product(),
            "+" => nums.sum(),
            _ => panic!("Unknown operator {operator}"),
        };

        grand_total += total;
    }

    grand_total
}

fn solve2(raw_contents: &str) -> u64 {
    let trimmed_contents = raw_contents.trim_end();

    let lines: Vec<&str> = trimmed_contents.lines().collect();
    let amount_rows = lines.len();
    let amount_columns = lines.iter().map(|line| line.len()).max().unwrap_or(0);

    // Column-row layout instead of the usual row-column.
    let mut chars: Vec<Vec<char>> = vec![vec![' '; amount_rows]; amount_columns];
    for (r, line) in lines.iter().enumerate() {
        for (c, cell) in line.chars().enumerate() {
            chars[c][r] = cell;
        }
    }

    let mut grand_total = 0;
    let mut numbers_to_process: Vec<u64> = Vec::new();
    for c in (0..amount_columns).rev() {
        if let Some((operator, number_chars)) = chars[c].split_last() {
            let number_str: String = number_chars
                .iter()
                .filter(|x| !x.is_whitespace())
                .collect();
            if !number_str.is_empty() {
                let number: u64 = number_str.trim().parse().unwrap();
                numbers_to_process.push(number);

                match operator {
                    '+' => {
                        let total: u64 = numbers_to_process.iter().sum();
                        grand_total += total;
                        numbers_to_process.clear();
                    }
                    '*' => {
                        let total: u64 = numbers_to_process.iter().product();
                        grand_total += total;
                        numbers_to_process.clear();
                    }
                    ' ' => {}
                    _ => panic!("Unknown operator {operator}"),
                }
            }
        }
    }

    grand_total
}

fn main() {
    let example_grand_total = solve(EXAMPLE);
    println!("Result grand total example: {}", example_grand_total);
    let example_corrected_grand_total = solve2(EXAMPLE);
    println!(
        "Result corrected grand total example: {}",
        example_corrected_grand_total
    );
    println!();

    let actual_grand_total = solve(ACTUAL);
    println!("Result grand total actual: {}", actual_grand_total);
    let actual_corrected_grand_total = solve2(ACTUAL);
    println!(
        "Result correct grand total actual: {}",
        actual_corrected_grand_total
    );
    println!();

    println!("Done");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE), 4277556);
        assert_eq!(solve2(EXAMPLE), 3263827);
    }

    #[test]
    fn actual() {
        assert_eq!(solve(ACTUAL), 5322004718681);
        assert_eq!(solve2(ACTUAL), 9876636978528);
    }
}
