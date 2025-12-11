use std::{collections::HashMap, fs};

//              11111
// r/c012345678901234
// 0  .......S.......
// 1  .......|.......
// 2  ......|^|......
// 3  ......|.|......
// 4  .....|^|^|.....
// 5  .....|.|.|.....
// 6  ....|^|^|^|....
// 7  ....|.|.|.|....
// 8  ...|^|^|||^|...
// 9  ...|.|.|||.|...
// 10 ..|^|^|||^|^|..
// 11 ..|.|.|||.|.|..
// 12 .|^|||^||.||^|.
// 13 .|.|||.||.||.|.
// 14 |^|^|^|^|^|||^|
// 15 |.|.|.|.|.|||.|

fn _print_map(map: &Vec<Vec<char>>) {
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

fn count_paths(map: &mut Vec<Vec<char>>, amount_rows: usize, amount_columns: usize) -> u64 {
    let mut counts: HashMap<(usize, usize), u64> = HashMap::new();
    for c in 0..amount_columns {
        if map[amount_rows - 1][c] == '|' {
            counts.insert((amount_rows - 1, c), 1);
        }
    }

    for r in (0..amount_rows - 1).rev() {
        for c in 0..amount_columns {
            if map[r + 1][c] == '|' {
                counts.insert((r, c), *(counts.get(&(r + 1, c)).unwrap()));
            } else if map[r + 1][c] == '^' {
                counts.insert(
                    (r, c),
                    *(counts.get(&(r + 1, c - 1)).unwrap())
                        + *(counts.get(&(r + 1, c + 1)).unwrap()),
                );
            }
        }
    }

    *counts.get(&(0, amount_columns / 2)).unwrap()
}

fn solve(filename: &str) -> (u64, u64) {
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

    let amount_splits = count_splits(&mut map, amount_rows, amount_columns);
    let amount_paths = count_paths(&mut map, amount_rows, amount_columns);

    (amount_splits, amount_paths)
}

fn main() {
    let (example_amount_splits, example_amount_paths) = solve("src/input-example.txt");
    println!("Result amount splits example: {}", example_amount_splits);
    assert_eq!(example_amount_splits, 21);
    println!("Result amount paths example: {}", example_amount_paths);
    assert_eq!(example_amount_paths, 40);
    println!();

    let (actual_amount_splits, actual_amount_paths) = solve("src/input-actual.txt");
    println!("Result amount splits actual: {}", actual_amount_splits);
    assert_eq!(actual_amount_splits, 1550);
    println!("Result amount paths actual: {}", actual_amount_paths);
    assert_eq!(actual_amount_paths, 9897897326778);
    println!();

    println!("Done");
}
