use aoc::result_printer::print_results;
use std::collections::HashMap;
use std::collections::HashSet;

const ACTUAL: &str = include_str!("../input/actual.txt").trim_ascii_end();

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, PartialOrd, Ord)]
struct Point {
    row: usize,
    column: usize,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct Segment {
    point1: Point,
    point2: Point,
}

impl Segment {
    fn new(a: Point, b: Point) -> Self {
        // Trick to make sure a->b and b->a are always the same line.
        Self {
            point1: a.min(b),
            point2: a.max(b),
        }
    }
}

fn parse_trees(input: &str) -> HashSet<Point> {
    let mut trees: HashSet<Point> = HashSet::new();

    for (row, line) in input.lines().enumerate() {
        for (column, cell) in line.chars().enumerate() {
            if cell == '#' {
                trees.insert(Point { row, column });
            }
        }
    }

    trees
}

fn count_squares(trees: &HashSet<Point>) -> usize {
    let mut count: usize = 0;
    let max_index = trees.iter().map(|p| p.row.max(p.column)).max().unwrap();

    for point in trees.iter() {
        for i in (point.column + 1)..=max_index {
            let size = i - point.column;

            if trees.contains(&Point {
                row: point.row + size,
                column: point.column,
            }) && trees.contains(&Point {
                row: point.row,
                column: point.column + size,
            }) && trees.contains(&Point {
                row: point.row + size,
                column: point.column + size,
            }) {
                count += 1;
            }
        }
    }

    count
}

// No need to take the square root, we don't need it to determine equality.
fn squared_length(line: &Segment) -> usize {
    let delta_rows = line.point2.row.abs_diff(line.point1.row);
    let delta_columns = line.point2.column.abs_diff(line.point1.column);
    delta_rows.pow(2) + delta_columns.pow(2)
}

fn count_rotated_squares(trees: &HashSet<Point>) -> usize {
    let mut diagonals_by_length: HashMap<usize, HashSet<Segment>> = HashMap::new();

    for point1 in trees.iter() {
        for point2 in trees.iter() {
            if point1 != point2 {
                let diagonal = Segment::new(*point1, *point2);
                let length = squared_length(&diagonal);
                diagonals_by_length
                    .entry(length)
                    .or_default()
                    .insert(diagonal);
            }
        }
    }

    let mut count: usize = 0;

    for diagonals in diagonals_by_length.values_mut() {
        while let Some(&diagonal) = diagonals.iter().next() {
            diagonals.remove(&diagonal);

            for other in diagonals.iter() {
                let side1 = Segment::new(diagonal.point1, other.point1);
                let side2 = Segment::new(other.point1, diagonal.point2);
                let side3 = Segment::new(diagonal.point2, other.point2);
                let side4 = Segment::new(other.point2, diagonal.point1);

                let side_length = [&side1, &side2, &side3, &side4].map(squared_length);
                if side_length.iter().all(|&dlength| dlength == side_length[0]) {
                    count += 1;
                }
            }
        }
    }

    count
}

fn main() {
    let trees = parse_trees(ACTUAL);
    print_results(|| count_squares(&trees), || count_rotated_squares(&trees));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(
            count_squares(&parse_trees(concat!(
                "#...#\n\
                 .....\n\
                 .....\n\
                 .....\n\
                 #...#"
            ))),
            1
        );

        assert_eq!(
            count_squares(&parse_trees(concat!(
                ".#..#\n\
                 .....\n\
                 .....\n\
                 .#..#\n\
                 ....."
            ))),
            1
        );

        assert_eq!(
            count_squares(&parse_trees(concat!(
                ".....\n\
                 .....\n\
                 .##..\n\
                 .##..\n\
                 ....."
            ))),
            1
        );

        assert_eq!(
            count_squares(&parse_trees(concat!(
                "#.###\n\
                 .##.#\n\
                 ##.##\n\
                 .#.#.\n\
                 .##.#"
            ))),
            1
        );

        assert_eq!(
            count_squares(&parse_trees(concat!(
                "#..#\n\
                 .##.\n\
                 .##.\n\
                 #..#"
            ))),
            2
        );

        assert_eq!(
            count_squares(&parse_trees(concat!(
                "#...#\n\
                 .....\n\
                 ..#.#\n\
                 .....\n\
                 #.#.#"
            ))),
            2
        );

        assert_eq!(
            count_squares(&parse_trees(concat!(
                "#...#..\n\
                 .......\n\
                 ..#...#\n\
                 .......\n\
                 #...#..\n\
                 .......\n\
                 ..#...#"
            ))),
            2
        );

        assert_eq!(
            count_squares(&parse_trees(concat!(
                ".##..\n\
                 .##.#\n\
                 .....\n\
                 #.##.\n\
                 ..##."
            ))),
            2
        );

        assert_eq!(
            count_squares(&parse_trees(concat!(
                "#.#.#\n\
                 .....\n\
                 #.#.#\n\
                 .....\n\
                 #.#.#"
            ))),
            5
        );

        assert_eq!(
            count_squares(&parse_trees(concat!(
                "#####\n\
                 #####\n\
                 #####\n\
                 #####\n\
                 #####"
            ))),
            30
        )
    }

    #[test]
    fn actual_1() {
        assert_eq!(count_squares(&parse_trees(ACTUAL)), 273);
    }

    #[test]
    fn example_2() {
        assert_eq!(
            count_rotated_squares(&parse_trees(concat!(
                "#...#\n\
                 .....\n\
                 .....\n\
                 .....\n\
                 #...#"
            ))),
            1
        );

        assert_eq!(
            count_rotated_squares(&parse_trees(concat!(
                ".#...\n\
                 ....#\n\
                 .....\n\
                 #....\n\
                 ...#."
            ))),
            1
        );

        assert_eq!(
            count_rotated_squares(&parse_trees(concat!(
                "..#..\n\
                 .....\n\
                 #...#\n\
                 .....\n\
                 ..#.."
            ))),
            1
        );

        assert_eq!(
            count_rotated_squares(&parse_trees(concat!(
                "....#..\n\
                 .......\n\
                 #......\n\
                 .......\n\
                 ......#\n\
                 .......\n\
                 ..#...."
            ))),
            1
        );

        assert_eq!(
            count_rotated_squares(&parse_trees(concat!(
                "#..#..#\n\
                 .......\n\
                 .......\n\
                 #..#..#\n\
                 .......\n\
                 .......\n\
                 #..#..#"
            ))),
            6
        );

        assert_eq!(
            count_rotated_squares(&parse_trees(concat!(
                "..#....\n\
                 ....#..\n\
                 .#....#\n\
                 ...#...\n\
                 #....#.\n\
                 ..#....\n\
                 ....#.."
            ))),
            6
        );

        assert_eq!(
            count_rotated_squares(&parse_trees(concat!(
                "#.###\n\
                 .##.#\n\
                 ##.##\n\
                 .#.#.\n\
                 .##.#"
            ))),
            5
        );

        assert_eq!(
            count_rotated_squares(&parse_trees(concat!(
                "#######\n\
                 #######\n\
                 #######\n\
                 #######\n\
                 #######\n\
                 #######\n\
                 #######"
            ))),
            196
        );
    }

    #[test]
    fn actual_2() {
        assert_eq!(count_rotated_squares(&parse_trees(ACTUAL)), 972);
    }
}
