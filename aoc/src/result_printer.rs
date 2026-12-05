use std::fmt::Display;

pub fn print_results<AnswerPart1: Display, AnswerPart2: Display>(
    part1: AnswerPart1,
    part2: AnswerPart2,
) {
    println!("Result actual 1: {}", part1);
    println!("Result actual 2: {}", part2);
    println!();
}
