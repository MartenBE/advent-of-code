use std::fmt::Display;

pub fn print_results<AnswerPart1: Display, AnswerPart2: Display>(
    results: (AnswerPart1, AnswerPart2),
) {
    println!("Result actual 1: {}", results.0);
    println!("Result actual 2: {}", results.1);
    println!();
}
