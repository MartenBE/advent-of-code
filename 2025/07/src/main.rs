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

fn draw_beams(map: &mut [Vec<char>], amount_rows: usize, amount_columns: usize) -> u64 {
    let mut amount_splits = 0;

    for row_index in 1..amount_rows {
        for column_index in 0..amount_columns {
            let above = map[row_index - 1][column_index];
            let current = map[row_index][column_index];

            if above == 'S' || (current == '.' && above == '|') {
                map[row_index][column_index] = '|';
            } else if current == '^' && above == '|' {
                map[row_index][column_index - 1] = '|';
                map[row_index][column_index + 1] = '|';
                amount_splits += 1;
            }
        }
    }

    amount_splits
}

fn count_paths_in(map: &mut [Vec<char>], amount_rows: usize, amount_columns: usize) -> u64 {
    let mut counts: HashMap<(usize, usize), u64> = HashMap::new();
    let last_row_index = amount_rows - 1;
    for (column_index, &column) in map[last_row_index].iter().enumerate() {
        if column == '|' {
            counts.insert((last_row_index, column_index), 1);
        }
    }

    for row_index in (0..last_row_index).rev() {
        for (column_index, &column) in map[row_index + 1].iter().enumerate() {
            if column == '|' {
                counts.insert(
                    (row_index, column_index),
                    *(counts.get(&(row_index + 1, column_index)).unwrap()),
                );
            } else if column == '^' {
                counts.insert(
                    (row_index, column_index),
                    *(counts.get(&(row_index + 1, column_index - 1)).unwrap())
                        + *(counts.get(&(row_index + 1, column_index + 1)).unwrap()),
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
