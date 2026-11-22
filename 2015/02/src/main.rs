use aoc::result_printer::print_result_actual_only;

const ACTUAL: &str = include_str!("../input/actual.txt").trim_ascii_end();

fn needed_paper(dimensions: &str) -> u32 {
    let sides: Vec<u32> = dimensions
        .split('x')
        .map(|s| s.parse().expect("dimension is not a number"))
        .collect();

    let [l, w, h] = sides[..] else {
        panic!("expected 3 dimensions, got {dimensions:?}");
    };

    let min_side = (l * w).min(w * h).min(h * l);

    (2 * l * w) + (2 * w * h) + (2 * h * l) + min_side
}

fn total_needed_paper(all_dimensions: &str) -> u32 {
    all_dimensions
        .lines()
        .map(|dimensions| needed_paper(dimensions))
        .sum()
}

fn needed_ribbon(dimensions: &str) -> u32 {
    let sides: Vec<u32> = dimensions
        .split('x')
        .map(|s| s.parse().expect("dimension is not a number"))
        .collect();

    let [l, w, h] = sides[..] else {
        panic!("expected 3 dimensions, got {dimensions:?}");
    };

    let min_loop = (2 * (l + w)).min(2 * (w + h)).min(2 * (h + l));
    let bow = l * w * h;

    min_loop + bow
}

fn total_needed_ribbon(all_dimensions: &str) -> u32 {
    all_dimensions
        .lines()
        .map(|dimensions| needed_ribbon(dimensions))
        .sum()
}

fn main() {
    print_result_actual_only((total_needed_paper(ACTUAL), total_needed_ribbon(ACTUAL)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(needed_paper("2x3x4"), 58);
        assert_eq!(needed_paper("1x1x10"), 43);
    }

    #[test]
    fn actual_1() {
        assert_eq!(total_needed_paper(ACTUAL), 1586300);
    }

    #[test]
    fn example_2() {
        assert_eq!(needed_ribbon("2x3x4"), 34);
        assert_eq!(needed_ribbon("1x1x10"), 14);
    }

    // #[test]
    // fn actual_2() {
    //     assert_eq!(determine_basement_index(ACTUAL), 1783);
    // }
}
