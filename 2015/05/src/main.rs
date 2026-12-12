use aoc::result_printer::print_results;

const ACTUAL: &str = include_str!("../input/actual.txt").trim_ascii();

fn has_three_vowels(input: &str) -> bool {
    const VOWELS: [char; 5] = ['a', 'e', 'i', 'o', 'u'];

    input.chars().filter(|c| VOWELS.contains(c)).count() >= 3
}

fn has_double_letter(input: &str) -> bool {
    input.as_bytes().windows(2).any(|pair| pair[0] == pair[1])
}

fn has_forbidden_letter_pairs(input: &str) -> bool {
    const FORBIDDEN_LETTER_PAIRS: [&str; 4] = ["ab", "cd", "pq", "xy"];

    FORBIDDEN_LETTER_PAIRS
        .iter()
        .any(|pair| input.contains(pair))
}

fn is_nice(input: &str) -> bool {
    has_three_vowels(input) && has_double_letter(input) && !has_forbidden_letter_pairs(input)
}

fn total_nice_strings(input: &str) -> usize {
    input.lines().filter(|s| is_nice(s)).count()
}

fn has_repeated_pair(input: &str) -> bool {
    let chars = input.as_bytes();

    for i in 0..chars.len() - 3 {
        for j in (i + 2)..(chars.len() - 1) {
            if chars[i] == chars[j] && chars[i + 1] == chars[j + 1] {
                return true;
            }
        }
    }

    false
}

fn has_letter_sandwich(input: &str) -> bool {
    input.as_bytes().windows(3).any(|w| w[0] == w[2])
}

fn is_nice2(input: &str) -> bool {
    has_repeated_pair(input) && has_letter_sandwich(input)
}

fn total_nice2_strings(input: &str) -> usize {
    input.lines().filter(|s| is_nice2(s)).count()
}

fn main() {
    print_results(
        || total_nice_strings(ACTUAL),
        || total_nice2_strings(ACTUAL),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert!(is_nice("ugknbfddgicrmopn"));
        assert!(is_nice("aaa"));
        assert!(!is_nice("jchzalrnumimnmhp"));
        assert!(!is_nice("haegwjzuvuyypxyu"));
        assert!(!is_nice("dvszwmarrgswjxmb"));
    }

    #[test]
    fn actual_1() {
        assert_eq!(total_nice_strings(ACTUAL), 236);
    }

    #[test]
    fn example_2() {
        assert!(is_nice2("qjhvhtzxzqqjkmpb"));
        assert!(is_nice2("xxyxx"));
        assert!(!is_nice2("uurcxstgmygtbstg"));
        assert!(!is_nice2("ieodomkazucvgmuy"));
    }

    #[test]
    fn actual_2() {
        assert_eq!(total_nice2_strings(ACTUAL), 51);
    }
}
