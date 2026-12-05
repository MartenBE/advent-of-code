use aoc::result_printer::print_results;

const ACTUAL: &str = include_str!("../input/actual.txt").trim_ascii_end();

fn main() {
    print_results(|| 0, || 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(true, true);
    }

    #[test]
    fn actual_1() {}

    #[test]
    fn example_2() {}

    #[test]
    fn actual_2() {}
}
