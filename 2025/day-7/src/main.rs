use std::fs;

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

fn count_paths(
    map: &Vec<Vec<char>>,
    amount_rows: usize,
    mut r: usize,
    c: usize,
    amount_paths: &mut u64,
) -> () {
    assert_eq!(map[r][c], '|');

    while r < amount_rows && map[r][c] == '|' {
        r += 1;
    }

    if r >= amount_rows {
        *amount_paths += 1;
        dbg!(r, c, amount_paths);
        return;
    }

    assert_eq!(map[r][c], '^');

    let left_count = count_paths(map, amount_rows, r, c - 1, amount_paths);
    let right_count = count_paths(map, amount_rows, r, c + 1, amount_paths);

    let max_count = left_count.max(right_count);

    max_count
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

    let r_start = 0;
    let c_start = amount_columns / 2;
    assert_eq!(map[r_start][c_start], 'S');
    let r_first_beam = r_start + 1;
    let c_first_beam = c_start;
    assert_eq!(map[r_first_beam][c_first_beam], '|');

    let mut amount_paths = 0;
    count_paths(
        &map,
        amount_rows,
        r_first_beam,
        c_first_beam,
        &mut amount_paths,
    );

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
    // assert_eq!(actual_amount_paths, 9876636978528);
    println!();

    println!("Done");
}
