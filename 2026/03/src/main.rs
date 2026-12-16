use aoc::result_printer::print_results;
use std::collections::HashSet;

const ACTUAL: &str = include_str!("../input/actual.txt").trim_ascii_end();

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, PartialOrd, Ord)]
struct Point {
    row: i64,
    column: i64,
}

#[derive(Debug, Eq, Hash, PartialEq)]
struct Corners {
    corners: [Point; 4], // Always sorted.
}

impl Corners {
    fn new(mut corners: [Point; 4]) -> Self {
        corners.sort();
        Self { corners }
    }
}

fn parse_trees(input: &str) -> HashSet<Point> {
    let mut trees: HashSet<Point> = HashSet::new();

    for (row, line) in input.lines().enumerate() {
        for (column, cell) in line.chars().enumerate() {
            if cell == '#' {
                trees.insert(Point {
                    row: row as i64,
                    column: column as i64,
                });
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

fn other_square_points(point1: &Point, point2: &Point) -> (Corners, Corners) {
    let delta_rows: i64 = point2.row - point1.row;
    let delta_columns: i64 = point2.column - point1.column;

    let corners_a = Corners::new([
        *point1,
        *point2,
        Point {
            row: point2.row + delta_columns,
            column: point2.column - delta_rows,
        },
        Point {
            row: point1.row + delta_columns,
            column: point1.column - delta_rows,
        },
    ]);

    let corners_b = Corners::new([
        *point1,
        *point2,
        Point {
            row: point2.row - delta_columns,
            column: point2.column + delta_rows,
        },
        Point {
            row: point1.row - delta_columns,
            column: point1.column + delta_rows,
        },
    ]);

    (corners_a, corners_b)
}

fn count_rotated_squares(trees: &HashSet<Point>) -> usize {
    let mut squares: HashSet<Corners> = HashSet::new();

    for point1 in trees.iter() {
        for point2 in trees.iter() {
            if point1 != point2 {
                let (corners_a, corners_b) = other_square_points(point1, point2);

                // Check all corners instead of corners_a.corners[2] and corners_a.corners[2],
                // because Corners::new() sorts the points, so 2 or 3 could be any of the 4 points.
                if corners_a.corners.iter().all(|p| trees.contains(p)) {
                    squares.insert(corners_a);
                }

                if corners_b.corners.iter().all(|p| trees.contains(p)) {
                    squares.insert(corners_b);
                }
            }
        }
    }

    squares.len()
}

fn main() {
    let trees = parse_trees(ACTUAL);
    print_results(|| count_squares(&trees), || count_rotated_squares(&trees));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(clippy::useless_concat)]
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

    #[allow(clippy::useless_concat)]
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
