use aoc::result_printer::print_results;

use geo::{Contains, Coord, LineString, Polygon, Rect, coord};

const ACTUAL: &str = include_str!("../input/actual.txt");

// https://mathematicsart.com/solved-exercises/solution-intersection-of-two-line-segments/
// https://www.youtube.com/watch?v=bvlIYX9cgls
// https://www.geeksforgeeks.org/dsa/check-if-two-given-line-segments-intersect/
// https://www.dinocajic.com/clockwise-and-counterclockwise-line-segment-intersection/
// TODO: Coordinate compression.
// TODO: Faster algorithms, the current approach is too slow.

fn max_area_of(points: &[Coord]) -> f64 {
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

fn max_redgreen_area_of(points: &[Coord]) -> f64 {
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

fn parse_points(contents: &str) -> Vec<Coord> {
    let mut points: Vec<Coord> = Vec::new();
    for line in contents.trim_end().lines() {
        let (prefix, suffix) = line.split_once(',').unwrap();
        let column: f64 = prefix.parse().unwrap();
        let row: f64 = suffix.parse().unwrap();
        points.push(coord! {
            x: column,
            y: row,
        });
    }

    points
}

fn max_area(contents: &str) -> u64 {
    max_area_of(&parse_points(contents)) as u64
}

fn max_redgreen_area(contents: &str) -> u64 {
    max_redgreen_area_of(&parse_points(contents)) as u64
}

fn main() {
    print_results(|| max_area(ACTUAL), || max_redgreen_area(ACTUAL));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../input/example.txt");

    #[test]
    fn example_1() {
        assert_eq!(max_area(EXAMPLE), 50);
    }

    #[test]
    fn actual_1() {
        assert_eq!(max_area(ACTUAL), 4760959496);
    }

    #[test]
    fn example_2() {
        assert_eq!(max_redgreen_area(EXAMPLE), 24);
    }

    #[test]
    fn actual_2() {
        assert_eq!(max_redgreen_area(ACTUAL), 1343576598);
    }
}
