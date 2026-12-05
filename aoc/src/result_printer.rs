use std::fmt::Display;
use std::time::{Duration, Instant};

fn timed<T>(f: impl FnOnce() -> T) -> (T, Duration) {
    let start = Instant::now();
    let result = f();
    (result, start.elapsed())
}

pub fn print_results<AnswerPart1: Display, AnswerPart2: Display>(
    part1: impl FnOnce() -> AnswerPart1,
    part2: impl FnOnce() -> AnswerPart2,
) {
    let (answer1, elapsed1) = timed(part1);
    println!("Result actual 1: {answer1} ({elapsed1:.2?})");
    let (answer2, elapsed2) = timed(part2);
    println!("Result actual 2: {answer2} ({elapsed2:.2?})");
    println!();
}

