use std::fs;

use geo::algorithm::line_measures::Euclidean;
use geo::{
    Area, Contains, Coord, EuclideanLength, Intersects, Length, Line, LineString, Polygon, Rect,
    coord,
};

// https://mathematicsart.com/solved-exercises/solution-intersection-of-two-line-segments/
// https://www.youtube.com/watch?v=bvlIYX9cgls
// https://www.geeksforgeeks.org/dsa/check-if-two-given-line-segments-intersect/
// https://www.dinocajic.com/clockwise-and-counterclockwise-line-segment-intersection/
// TODO: Coordinate compression.
// TODO: Faster algorithms, the current approach is too slow.

fn max_area(points: &[Coord]) -> f64 {
    let mut max_area: f64 = 0.0;

    for i in 0..points.len() {
        for j in (i + 1)..points.len() {
            let p1 = points[i];
            let p2 = points[j];
            let dx = (p2.x - p1.x).abs() + 1.0;
            let dy = (p2.y - p1.y).abs() + 1.0;
            let area = dx * dy;
            max_area = max_area.max(area);
        }
    }

    max_area
}

fn max_redgreen_area(points: &[Coord]) -> f64 {
    let mut max_area: f64 = 0.0;

    let polygon = Polygon::new(LineString::from(points.to_vec()), vec![]);

    for i in 0..points.len() {
        for j in (i + 1)..points.len() {
            let dx = (points[j].x - points[i].x).abs() + 1.0;
            let dy = (points[j].y - points[i].y).abs() + 1.0;
            let area = dx * dy;

            if area > max_area {
                let rect = Rect::new(points[i], points[j]);
                if polygon.contains(&rect) {
                    max_area = area;
                }
            }
        }
    }

    max_area
}

fn solve(filename: &str) -> (u64, u64) {
    let raw_contents = fs::read_to_string(filename).expect("Can't read input file");
    let trimmed_contents = raw_contents.trim_end();

    let mut points: Vec<Coord> = Vec::new();
    for line in trimmed_contents.lines() {
        let (prefix, suffix) = line.split_once(',').unwrap();
        let column: f64 = prefix.parse().unwrap();
        let row: f64 = suffix.parse().unwrap();
        points.push(coord! {
            x: column,
            y: row,
        });
    }

    let max_area = max_area(&points) as u64;
    let max_redgreen_area = max_redgreen_area(&points) as u64;

    (max_area, max_redgreen_area)
}

fn main() {
    let (example_max_area, example_max_redgreen_area) = solve("src/input-example.txt");
    println!("Result max area example: {}", example_max_area);
    assert_eq!(example_max_area, 50);
    println!(
        "Result max redgreen area example: {}",
        example_max_redgreen_area
    );
    assert_eq!(example_max_redgreen_area, 24);
    println!();

    let (actual_max_area, actual_max_redgreen_area) = solve("src/input-actual.txt");
    println!("Result max area actual: {}", actual_max_area);
    assert_eq!(actual_max_area, 4760959496);
    println!(
        "Result max redgreen area actual: {}",
        actual_max_redgreen_area
    );
    assert_eq!(actual_max_redgreen_area, 1343576598);
    println!();

    println!("Done");
}
