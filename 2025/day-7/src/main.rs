use std::fs;

fn print_map(map: &Vec<Vec<char>>) {
    for row in map {
        for cell in row {
            print!("{}", cell);
        }
        println!();
    }
}

fn count_splits(map: &mut Vec<Vec<char>>, amount_rows: usize, amount_columns: usize) -> u64 {
    let mut amount_splits = 0;

    for r in 1..amount_rows {
        for c in 0..amount_columns {
            if map[r - 1][c] == 'S' {
                map[r][c] = '|';
            } else if map[r][c] == '|' {
                map[r][c] = '|';
            } else if map[r][c] == '.' && map[r - 1][c] == '|' {
                map[r][c] = '|';
            } else if map[r][c] == '^' && map[r - 1][c] == '|' {
                map[r][c - 1] = '|';
                map[r][c + 1] = '|';
                amount_splits += 1;
            }
        }
    }

    amount_splits
}

fn solve(filename: &str) -> u64 {
    let raw_contents = fs::read_to_string(filename).expect("Can't read input file");
    let trimmed_contents = raw_contents.trim_end();

    let lines: Vec<&str> = trimmed_contents.lines().collect();
    let amount_rows = lines.len();
    let amount_columns = lines
        .iter()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0);

    let mut map: Vec<Vec<char>> = vec![vec![' '; amount_columns]; amount_rows];
    for (r, line) in lines.iter().enumerate() {
        for (c, cell) in line.chars().enumerate() {
            map[r][c] = cell;
        }
    }

    count_splits(&mut map, amount_rows, amount_columns)
}

fn main() {
    let example_amount_splits = solve("src/input-example.txt");
    println!("Result amount splits example: {}", example_amount_splits);
    assert_eq!(example_amount_splits, 21);
    // let example_corrected_grand_total = solve2("src/input-example.txt");
    // println!(
    //     "Result corrected grand total example: {}",
    //     example_corrected_grand_total
    // );
    // assert_eq!(example_corrected_grand_total, 3263827);
    println!();

    let actual_amount_splits = solve("src/input-actual.txt");
    println!("Result amount splits actual: {}", actual_amount_splits);
    assert_eq!(actual_amount_splits, 1550);
    // let actual_corrected_grand_total = solve2("src/input-actual.txt");
    // println!(
    //     "Result correct grand total actual: {}",
    //     actual_corrected_grand_total
    // );
    // assert_eq!(actual_corrected_grand_total, 9876636978528);
    // println!();

    println!("Done");
}
