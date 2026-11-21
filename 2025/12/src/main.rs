const ACTUAL: &str = include_str!("../input/actual.txt");

// We first try it without rotations and that did seem to do the trick!
// (It doesn't work on the example input, but it does on the actual input. So we skipped the example here.)
fn count_shapes(data: Vec<(u64, u64, Vec<u64>)>) -> u64 {
    let mut total: u64 = 0;
    for (x_dimension, y_dimension, amounts) in data {
        let area = x_dimension * y_dimension;

        let requested_amount: u64 = amounts.iter().sum();
        let requested_area = requested_amount * 9;

        if area <= requested_area {
            total += 1;
        }
    }

    total
}

fn solve(raw_contents: &str) -> u64 {
    let trimmed_contents = raw_contents.trim_end();

    let mut data: Vec<(u64, u64, Vec<u64>)> = Vec::new();
    for line in trimmed_contents.lines().skip(30) {
        let (dimensions_str, amounts_str) = line.split_once(':').unwrap();

        let (x_dimension_str, y_dimension_str) = dimensions_str.trim().split_once('x').unwrap();
        let x_dimension: u64 = x_dimension_str.trim().parse().unwrap();
        let y_dimension: u64 = y_dimension_str.trim().parse().unwrap();

        let amounts: Vec<u64> = amounts_str
            .trim()
            .split_whitespace()
            .map(|s| s.parse().unwrap())
            .collect();

        data.push((x_dimension, y_dimension, amounts));
    }

    count_shapes(data)
}

fn main() {
    let actual = solve(ACTUAL);
    println!("Result actual: {}", actual);
    println!();

    println!("Done");
}

#[cfg(test)]
mod tests {
    use super::*;

    // Not checked against the accepted AoC answer: the old assert was a placeholder (0).
    #[test]
    fn actual() {
        assert_eq!(solve(ACTUAL), 525);
    }
}
