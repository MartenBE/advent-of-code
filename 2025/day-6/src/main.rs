use std::fs;

fn solve(filename: &str) -> u64 {
    let raw_contents = fs::read_to_string(filename).expect("Can't read input file");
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

fn solve2(filename: &str) -> u64 {
    let raw_contents = fs::read_to_string(filename).expect("Can't read input file");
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
                .into_iter()
                .filter(|x| !x.is_whitespace())
                .collect();
            if !number_str.is_empty() {
                let number: u64 = number_str.trim().parse().unwrap();
                numbers_to_process.push(number);

                match operator {
                    '+' => {
                        let total: u64 = numbers_to_process.iter().sum();
                        grand_total += total;
                        numbers_to_process = Vec::new();
                    }
                    '*' => {
                        let total: u64 = numbers_to_process.iter().product();
                        grand_total += total;
                        numbers_to_process = Vec::new();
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
    let example_grand_total = solve("src/input-example.txt");
    println!("Result grand total example: {}", example_grand_total);
    assert_eq!(example_grand_total, 4277556);
    let example_corrected_grand_total = solve2("src/input-example.txt");
    println!(
        "Result corrected grand total example: {}",
        example_corrected_grand_total
    );
    assert_eq!(example_corrected_grand_total, 3263827);
    println!();

    let actual_grand_total = solve("src/input-actual.txt");
    println!("Result grand total actual: {}", actual_grand_total);
    assert_eq!(actual_grand_total, 5322004718681);
    let actual_corrected_grand_total = solve2("src/input-actual.txt");
    println!(
        "Result correct grand total actual: {}",
        actual_corrected_grand_total
    );
    assert_eq!(actual_corrected_grand_total, 9876636978528);
    println!();

    println!("Done");
}
