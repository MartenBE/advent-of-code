use std::fs;

#[derive(PartialEq, Eq)]
struct Point {
    row: u64,
    column: u64,
}

fn largest_area(points: &[Point]) -> u64 {
    let mut largest_area: u64 = 0;

    for p1 in points {
        for p2 in points {
            if p1 != p2 {
                let amount_rows = p1.row.abs_diff(p2.row) + 1;
                let amount_columns = p1.column.abs_diff(p2.column) + 1;
                let area = amount_rows * amount_columns;

                largest_area = largest_area.max(area);
            }
        }
    }

    largest_area
}

// fn distance2(p1: Point, p2: Point) -> u64 {
//     let dx = p1.0.abs_diff(p2.0);
//     let dy = p1.1.abs_diff(p2.1);
//
//     dx*dx + dy*dy
// }

// fn largest_red_green_area(points: &[Point]) -> u64 {
//     let mut largest_area = 0;
//
//     let edges: Vec[]
//     for p1 in points {
//         for p2 in points {
//             if p1 != p2 {
//                 let dx = p1.0.abs_diff(p2.0) + 1;
//                 let dy = p1.1.abs_diff(p2.1) + 1;
//                 let area = dx * dy;
//
//                 largest_area = largest_area.max(area);
//             }
//         }
//     }
//
//     largest_area
// }

fn solve(filename: &str) -> (u64, u64) {
    let raw_contents = fs::read_to_string(filename).expect("Can't read input file");
    let trimmed_contents = raw_contents.trim_end();

    let mut points: Vec<Point> = Vec::new();
    for line in trimmed_contents.lines() {
        let (prefix, suffix) = line.split_once(',').unwrap();
        let row: u64 = prefix.parse().unwrap();
        let column: u64 = suffix.parse().unwrap();
        points.push(Point { row, column });
    }

    let largest_area = largest_area(&points);

    (largest_area, 0)
}

fn main() {
    let (example_largest_area, example_length_estimate) = solve("src/input-example.txt");
    println!("Result largest area example: {}", example_largest_area);
    assert_eq!(example_largest_area, 50);
    // println!(
    //     "Result length estimate example: {}",
    //     example_length_estimate
    // );
    // assert_eq!(example_length_estimate, 25272);
    println!();

    let (actual_largest_area, actual_length_estimate) = solve("src/input-actual.txt");
    println!("Result largest area actual: {}", actual_largest_area);
    assert_eq!(actual_largest_area, 4760959496);
    // println!("Result length estimate actual: {}", actual_length_estimate);
    // assert_eq!(actual_length_estimate, 3206508875);
    println!();

    println!("Done");
}
