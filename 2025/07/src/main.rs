use aoc::result_printer::print_results;
use std::collections::HashMap;

const ACTUAL: &str = include_str!("../input/actual.txt");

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

fn draw_beams(map: &mut Vec<Vec<char>>, amount_rows: usize, amount_columns: usize) -> u64 {
    let mut amount_splits = 0;

    for r in 1..amount_rows {
        for c in 0..amount_columns {
            let above = map[r - 1][c];
            let current = map[r][c];

            if above == 'S' || (current == '.' && above == '|') {
                map[r][c] = '|';
            } else if current == '^' && above == '|' {
                map[r][c - 1] = '|';
                map[r][c + 1] = '|';
                amount_splits += 1;
            }
        }
    }

    amount_splits
}

fn count_paths_in(map: &mut Vec<Vec<char>>, amount_rows: usize, amount_columns: usize) -> u64 {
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

fn parse_map(contents: &str) -> (Vec<Vec<char>>, usize, usize) {
    let lines: Vec<&str> = contents.trim_end().lines().collect();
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

    (map, amount_rows, amount_columns)
}

fn count_splits(contents: &str) -> u64 {
    let (mut map, amount_rows, amount_columns) = parse_map(contents);
    draw_beams(&mut map, amount_rows, amount_columns)
}

fn count_paths(contents: &str) -> u64 {
    let (mut map, amount_rows, amount_columns) = parse_map(contents);
    // The beams must be drawn before the paths can be counted.
    draw_beams(&mut map, amount_rows, amount_columns);
    count_paths_in(&mut map, amount_rows, amount_columns)
}

fn main() {
    print_results(|| count_splits(ACTUAL), || count_paths(ACTUAL));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../input/example.txt");

    #[test]
    fn example_1() {
        assert_eq!(count_splits(EXAMPLE), 21);
    }

    #[test]
    fn actual_1() {
        assert_eq!(count_splits(ACTUAL), 1550);
    }

    #[test]
    fn example_2() {
        assert_eq!(count_paths(EXAMPLE), 40);
    }

    #[test]
    fn actual_2() {
        assert_eq!(count_paths(ACTUAL), 9897897326778);
    }
}
