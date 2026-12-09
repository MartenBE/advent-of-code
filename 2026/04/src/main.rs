use aoc::result_printer::print_results;

const ACTUAL: &str = include_str!("../input/actual.txt").trim_ascii_end();

fn shortest_instruction_length(barcode: &str) -> usize {
    for period in 1..barcode.len() {
        let mut is_period_valid = true;

        let mut i = 0;
        while is_period_valid && i < barcode.len() {
            let mut expected_char = barcode.chars().nth(i).unwrap();

            let mut j = i + period;
            while is_period_valid && j < barcode.len() {
                let char_to_check = barcode.chars().nth(j).unwrap();

                if expected_char == '?' && char_to_check != '?' {
                    expected_char = char_to_check;
                }

                if char_to_check != expected_char && char_to_check != '?' {
                    is_period_valid = false;
                }

                j += period;
            }

            i += 1;
        }

        if is_period_valid {
            return period;
        }
    }

    barcode.len()
}

fn sum_shortest_instruction_length(barcodes: &str) -> usize {
    barcodes
        .lines()
        .map(|barcode| shortest_instruction_length(barcode))
        .sum()
}

fn main() {
    print_results(
        || sum_shortest_instruction_length(ACTUAL),
        || {
            shortest_instruction_length(
                &ACTUAL
                    .chars()
                    .filter(|c| !c.is_whitespace())
                    .collect::<String>(),
            )
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(shortest_instruction_length("rgbrgbrgbr"), 3);
        assert_eq!(shortest_instruction_length("?rv"), 2);
        assert_eq!(shortest_instruction_length("o??v???y"), 5);
        assert_eq!(shortest_instruction_length("??bg?v??"), 4);
        assert_eq!(shortest_instruction_length("??b?????"), 1);
        assert_eq!(shortest_instruction_length("???"), 1);
        assert_eq!(shortest_instruction_length("rgb"), 3);
    }

    #[test]
    fn actual_1() {
        assert_eq!(sum_shortest_instruction_length(ACTUAL), 7947);
    }

    #[test]
    fn example_2() {
        assert_eq!(
            shortest_instruction_length(
                "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
            ),
            16
        );
    }

    #[test]
    fn actual_2() {
        let cleaned_input: String = ACTUAL.chars().filter(|c| !c.is_whitespace()).collect();
        assert_eq!(shortest_instruction_length(&cleaned_input), 1759);
    }
}
