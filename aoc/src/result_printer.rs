use std::fmt::Display;

pub fn print_results<AnswerPart1: Display, AnswerPart2: Display>(
    result_examples: (AnswerPart1, AnswerPart2),
    result_actual: (AnswerPart1, AnswerPart2),
) {
    println!("Result example 1: {}", result_examples.0);
    println!("Result example 2: {}", result_examples.1);
    println!();

    println!("Result actual 1: {}", result_actual.0);
    println!("Result actual 2: {}", result_actual.1);
    println!();
}

pub fn print_single_result<Answer: Display>(result_example: Answer, result_actual: Answer) {
    println!("Result example: {}", result_example);
    println!();

    println!("Result actual: {}", result_actual);
    println!();
}

pub fn print_result_actual_only<AnswerPart1: Display, AnswerPart2: Display>(
    result_actual: (AnswerPart1, AnswerPart2),
) {
    println!("Result actual 1: {}", result_actual.0);
    println!("Result actual 2: {}", result_actual.1);
    println!();
}
