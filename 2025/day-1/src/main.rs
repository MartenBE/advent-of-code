use std::fs;
mod safe;

fn solve(filename: &str, size: i16, start: i16) -> (u16, u16) {
    let contents: String = fs::read_to_string(filename)
        .expect("Can't read input file");

    let mut safe = safe::Safe {
        value: start,
        size: size,
    };

    let mut amount_exact_zeroes: u16 = 0;
    let mut amount_passed_zeroes: u16 = 0;

    for line in contents.lines() {
        if !line.is_empty() {
            let direction: char = line[0..1].parse().unwrap();
            let amount: i16 = line[1..].parse().unwrap();

            let current_amount_passed_zeroes = safe.rotate(direction, amount);

            if safe.value == 0 {
                println!("-> Dial is at zero");
                amount_exact_zeroes += 1;
            }

            if current_amount_passed_zeroes > 0 {
                println!("-> Passed zero {} times", current_amount_passed_zeroes);
                amount_passed_zeroes += current_amount_passed_zeroes;
            }
        }
    }

    return (amount_exact_zeroes, amount_passed_zeroes);
}

fn main() {
    let (mut amount_exact_zeroes, mut amount_passed_zeroes) =
        solve("src/input-example.txt", 100, 50);
    println!(
        "Result amount exact zeroes example: {}",
        amount_exact_zeroes
    );
    println!(
        "Result amount passed zeroes example: {}",
        amount_passed_zeroes
    );
    println!(
        "Result amount total zeroes example: {}",
        (amount_exact_zeroes + amount_passed_zeroes)
    );

    println!();

    (amount_exact_zeroes, amount_passed_zeroes) = solve("src/input-actual.txt", 100, 50);
    println!("Result amount exact zeroes actual: {}", amount_exact_zeroes);
    println!(
        "Result amount passed zeroes actual: {}",
        amount_passed_zeroes
    );
    println!(
        "Result amount total zeroes actual: {}",
        (amount_exact_zeroes + amount_passed_zeroes)
    );

    println!();
    println!("Done");
}


